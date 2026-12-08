use axum::{
    extract::{Path, State, Multipart},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use axum_extra::extract::cookie::SignedCookieJar;
use std::collections::HashMap;
use uuid::Uuid;

use crate::{
    drive::projects::paths::clean_project_path,
    desktop::devices::{notify_devices, DeviceEvent},
    drive::models::{CreateProjectFileRequest, Project, ProjectEntrypoint, ProjectFile, UpdateProjectFileRequest},
    AppState,
};
use crate::db::sql;
use crate::realtime::live_documents;
use super::zip_import::{archive, policy::load_policy, ArchiveFile};
use super::{
    can_edit_role, decode_text_blob, editable_project, encode_text_blob, is_text_path, project_entrypoint_after_removal, project_role,
    read_only,
};

pub async fn list_project_files(
    State(state): State<AppState>,
    Path(id): Path<String>,
    jar: SignedCookieJar,
) -> Result<Json<Vec<ProjectFile>>, (StatusCode, String)> {
    let user_id_opt = jar.get("session_user_id").map(|c| c.value().to_string());
    project_role(&state, &id, &user_id_opt)
        .await
        .ok_or((StatusCode::UNAUTHORIZED, "Unauthorized".to_string()))?;

    let files = sqlx::query_as::<_, ProjectFile>(
        sql("SELECT id, project_id, path, kind, mime_type, created_at, updated_at FROM project_files WHERE project_id = $1 ORDER BY path ASC")
    )
    .bind(&id)
    .fetch_all(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    Ok(Json(files))
}

pub async fn create_project_file(
    State(state): State<AppState>,
    Path(id): Path<String>,
    jar: SignedCookieJar,
    Json(payload): Json<CreateProjectFileRequest>,
) -> Result<Json<ProjectFile>, (StatusCode, String)> {
    let user_id_opt = jar.get("session_user_id").map(|c| c.value().to_string());
    let (project, role) = project_role(&state, &id, &user_id_opt)
        .await
        .ok_or((StatusCode::UNAUTHORIZED, "Unauthorized".to_string()))?;
    if !can_edit_role(&role) {
        return Err(read_only());
    }

    let path = clean_project_path(&payload.path)?;
    let content = payload.content.unwrap_or_default();
    crate::accounts::storage::ensure_room(&state, &project.owner_id, content.len() as i64).await?;
    let file_id = Uuid::new_v4().to_string();

    sqlx::query(sql("INSERT INTO project_files (id, project_id, path, kind, content, mime_type) VALUES ($1, $2, $3, 'text', $4, 'text/plain')"))
    .bind(&file_id)
    .bind(&id)
    .bind(&path)
    .bind(encode_text_blob(&content))
    .execute(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    let file = sqlx::query_as::<_, ProjectFile>(sql("SELECT id, project_id, path, kind, mime_type, created_at, updated_at FROM project_files WHERE id = $1"))
    .bind(&file_id)
    .fetch_one(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    notify_devices(&state, &project.owner_id, DeviceEvent::project(&id)).await;

    crate::drive::activity::mark_project_edited(&state, &id, user_id_opt.as_deref()).await;
    Ok(Json(file))
}

struct StoredText {
    file_id: String,
    content: Option<Vec<u8>>,
}

async fn stored_text(state: &AppState, project_id: &str, path: &str) -> Result<Option<StoredText>, (StatusCode, String)> {
    let row = sqlx::query_as::<_, (String, Option<Vec<u8>>)>(sql("SELECT id, content FROM project_files WHERE project_id = $1 AND path = $2 AND kind = 'text'"))
        .bind(project_id)
        .bind(path)
        .fetch_optional(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?;
    Ok(row.map(|(file_id, content)| StoredText { file_id, content }))
}

async fn uploaded_text_content(state: &AppState, project_id: &str, path: &str, text: &str) -> Result<Vec<u8>, (StatusCode, String)> {
    Ok(match stored_text(state, project_id, path).await? {
        Some(stored) => live_documents::merge_text_into_blob(stored.content.as_deref(), text),
        None => encode_text_blob(text),
    })
}

async fn update_open_document(state: &AppState, project_id: &str, path: &str, text: &str) -> Result<(), (StatusCode, String)> {
    let Some(stored) = stored_text(state, project_id, path).await? else {
        return Ok(());
    };
    let room_id = live_documents::project_file_room(project_id, &stored.file_id);
    if live_documents::room(state, &room_id).await.is_none() {
        return Ok(());
    }
    let content = live_documents::store_text(state, &room_id, stored.content.as_deref(), text).await;
    sqlx::query(sql("UPDATE project_files SET content = $1 WHERE id = $2"))
        .bind(content)
        .bind(&stored.file_id)
        .execute(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?;
    Ok(())
}

struct ProjectUpload {
    path: String,
    mime_type: String,
    data: Vec<u8>,
}

impl ProjectUpload {
    fn from_archive(folder: &Option<String>, file: ArchiveFile) -> Result<Self, (StatusCode, String)> {
        let path = clean_project_path(&within_folder(folder, &file.path))?;
        Ok(Self { mime_type: crate::templates::create::mime_type(&path).to_string(), path, data: file.data })
    }
}

fn within_folder(folder: &Option<String>, path: &str) -> String {
    match folder {
        Some(folder) => format!("{folder}/{path}"),
        None => path.to_string(),
    }
}

async fn stored_sizes(state: &AppState, project_id: &str) -> Result<HashMap<String, i64>, (StatusCode, String)> {
    let rows = sqlx::query_as::<_, (String, i64)>(sql("SELECT path, CAST(COALESCE(LENGTH(content), 0) AS BIGINT) FROM project_files WHERE project_id = $1"))
        .bind(project_id)
        .fetch_all(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?;
    Ok(rows.into_iter().collect())
}

/// Writes uploaded files into a project, replacing files at the same paths, and returns the stored paths.
async fn store_uploads(state: &AppState, project: &Project, uploads: Vec<ProjectUpload>) -> Result<Vec<String>, (StatusCode, String)> {
    let existing = stored_sizes(state, &project.id).await?;
    let mut added_bytes = 0i64;
    for upload in &uploads {
        let size = if is_text_path(&upload.path) { encode_text_blob(&String::from_utf8_lossy(&upload.data)).len() } else { upload.data.len() };
        added_bytes += size as i64 - existing.get(&upload.path).copied().unwrap_or(0);
    }
    crate::accounts::storage::ensure_room(state, &project.owner_id, added_bytes).await?;

    let mut rows = Vec::with_capacity(uploads.len());
    let mut replaced_texts = Vec::new();
    for upload in uploads {
        let (kind, content) = if is_text_path(&upload.path) {
            let text = String::from_utf8_lossy(&upload.data).into_owned();
            let content = if existing.contains_key(&upload.path) {
                let content = uploaded_text_content(state, &project.id, &upload.path, &text).await?;
                replaced_texts.push((upload.path.clone(), text));
                content
            } else {
                encode_text_blob(&text)
            };
            ("text", content)
        } else {
            ("binary", upload.data)
        };
        rows.push((upload.path, kind, content, upload.mime_type));
    }

    let mut transaction = state.db.begin().await.map_err(crate::http::server_errors::hidden)?;
    let mut stored = Vec::with_capacity(rows.len());
    for (path, kind, content, mime_type) in rows {
        sqlx::query(
            sql("INSERT INTO project_files (id, project_id, path, kind, content, mime_type, updated_at) VALUES ($1, $2, $3, $4, $5, $6, $7) \
             ON CONFLICT (project_id, path) DO UPDATE SET content = excluded.content, kind = excluded.kind, mime_type = excluded.mime_type, updated_at = excluded.updated_at")
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&project.id)
        .bind(&path)
        .bind(kind)
        .bind(content)
        .bind(&mime_type)
        .bind(crate::db::timestamp_now())
        .execute(&mut *transaction)
        .await
        .map_err(crate::http::server_errors::hidden)?;
        stored.push(path);
    }
    transaction.commit().await.map_err(crate::http::server_errors::hidden)?;

    for (path, text) in replaced_texts {
        update_open_document(state, &project.id, &path, &text).await?;
    }
    Ok(stored)
}

fn is_zip_name(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".zip")
}

/// Accepts any number of `file` parts. An optional `folder` text part sent before them places the files in that folder.
/// ZIP archives are unpacked in place of being stored, unless the administrator turned ZIP import off.
pub async fn upload_project_file(
    State(state): State<AppState>,
    Path(id): Path<String>,
    jar: SignedCookieJar,
    mut multipart: Multipart,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let user_id_opt = jar.get("session_user_id").map(|c| c.value().to_string());
    let (project, role) = project_role(&state, &id, &user_id_opt)
        .await
        .ok_or((StatusCode::UNAUTHORIZED, "Unauthorized".to_string()))?;
    if !can_edit_role(&role) {
        return Err(read_only());
    }

    let mut folder = None;
    let mut uploads = vec![];
    let mut zip_policy = None;

    while let Some(field) = multipart.next_field().await.map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))? {
        if field.name() == Some("folder") && field.file_name().is_none() {
            let text = field.text().await.map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
            folder = if text.trim().is_empty() { None } else { Some(clean_project_path(&text)?) };
            continue;
        }
        let name = field.file_name().unwrap_or("unnamed").to_string();
        let mime_type = field.content_type().unwrap_or("application/octet-stream").to_string();
        let data = field.bytes().await.map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?.to_vec();
        crate::integrations::virus_scan::check(&data, &name).await?;

        if is_zip_name(&name) {
            if zip_policy.is_none() {
                zip_policy = Some(load_policy(&state).await);
            }
            let policy = zip_policy.clone().unwrap_or_default();
            if policy.enabled {
                let files = tokio::task::spawn_blocking(move || archive::unpack_keeping_folders(data, &policy))
                    .await
                    .map_err(crate::http::server_errors::hidden)??;
                for file in files {
                    uploads.push(ProjectUpload::from_archive(&folder, file)?);
                }
                continue;
            }
        }
        uploads.push(ProjectUpload { path: clean_project_path(&within_folder(&folder, &name))?, mime_type, data });
    }

    let uploaded = store_uploads(&state, &project, uploads).await?;

    notify_devices(&state, &project.owner_id, DeviceEvent::project(&id)).await;

    crate::drive::activity::mark_project_edited(&state, &id, user_id_opt.as_deref()).await;
    Ok(Json(serde_json::json!({ "files": uploaded })))
}

pub async fn get_project_file(
    State(state): State<AppState>,
    Path((id, file_id)): Path<(String, String)>,
    jar: SignedCookieJar,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let user_id_opt = jar.get("session_user_id").map(|c| c.value().to_string());
    project_role(&state, &id, &user_id_opt)
        .await
        .ok_or((StatusCode::UNAUTHORIZED, "Unauthorized".to_string()))?;

    let file = sqlx::query_as::<_, (String, String, Option<Vec<u8>>)>(
        sql("SELECT kind, mime_type, content FROM project_files WHERE id = $1 AND project_id = $2")
    )
    .bind(&file_id)
    .bind(&id)
    .fetch_optional(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?
    .ok_or((StatusCode::NOT_FOUND, "File not found".to_string()))?;

    let (kind, mime_type, content) = file;
    let bytes = content.unwrap_or_default();

    if kind == "binary" {
        Ok(crate::security::user_content::response(&mime_type, bytes))
    } else {
        Ok(crate::security::user_content::text_response(decode_text_blob(&bytes)))
    }
}

pub async fn update_project_file(
    State(state): State<AppState>,
    Path((id, file_id)): Path<(String, String)>,
    jar: SignedCookieJar,
    Json(payload): Json<UpdateProjectFileRequest>,
) -> Result<Json<ProjectEntrypoint>, (StatusCode, String)> {
    let user_id_opt = jar.get("session_user_id").map(|c| c.value().to_string());
    let project = editable_project(&state, &id, &user_id_opt).await?;
    let path = clean_project_path(&payload.path)?;
    let old_path = project_file_path(&state, &id, &file_id).await?;

    let mut transaction = state.db.begin().await.map_err(crate::http::server_errors::hidden)?;
    sqlx::query(sql("UPDATE project_files SET path = $1 WHERE id = $2 AND project_id = $3"))
        .bind(&path)
        .bind(&file_id)
        .bind(&id)
        .execute(&mut *transaction)
        .await
        .map_err(crate::http::server_errors::hidden)?;

    let entrypoint = if old_path == project.entrypoint { path } else { project.entrypoint.clone() };
    if entrypoint != project.entrypoint {
        sqlx::query(sql("UPDATE projects SET entrypoint = $1 WHERE id = $2"))
            .bind(&entrypoint)
            .bind(&id)
            .execute(&mut *transaction)
            .await
            .map_err(crate::http::server_errors::hidden)?;
    }
    transaction.commit().await.map_err(crate::http::server_errors::hidden)?;

    notify_devices(&state, &project.owner_id, DeviceEvent::project(&id)).await;

    crate::drive::activity::mark_project_edited(&state, &id, user_id_opt.as_deref()).await;
    Ok(Json(ProjectEntrypoint { entrypoint }))
}

async fn project_file_path(state: &AppState, project_id: &str, file_id: &str) -> Result<String, (StatusCode, String)> {
    sqlx::query_as::<_, (String,)>(sql("SELECT path FROM project_files WHERE id = $1 AND project_id = $2"))
        .bind(file_id)
        .bind(project_id)
        .fetch_optional(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?
        .map(|(path,)| path)
        .ok_or((StatusCode::NOT_FOUND, "File not found".to_string()))
}

pub async fn delete_project_file(
    State(state): State<AppState>,
    Path((id, file_id)): Path<(String, String)>,
    jar: SignedCookieJar,
) -> Result<Json<ProjectEntrypoint>, (StatusCode, String)> {
    let user_id_opt = jar.get("session_user_id").map(|c| c.value().to_string());
    let project = editable_project(&state, &id, &user_id_opt).await?;
    let old_path = project_file_path(&state, &id, &file_id).await?;

    let mut transaction = state.db.begin().await.map_err(crate::http::server_errors::hidden)?;
    sqlx::query(sql("DELETE FROM project_files WHERE id = $1 AND project_id = $2"))
        .bind(&file_id)
        .bind(&id)
        .execute(&mut *transaction)
        .await
        .map_err(crate::http::server_errors::hidden)?;

    let entrypoint = if old_path == project.entrypoint {
        let remaining_paths: Vec<String> = sqlx::query_as::<_, (String,)>(sql("SELECT path FROM project_files WHERE project_id = $1"))
            .bind(&id)
            .fetch_all(&mut *transaction)
            .await
            .map_err(crate::http::server_errors::hidden)?
            .into_iter()
            .map(|(path,)| path)
            .collect();
        project_entrypoint_after_removal(&project.entrypoint, &remaining_paths)
    } else {
        project.entrypoint.clone()
    };
    if entrypoint != project.entrypoint {
        sqlx::query(sql("UPDATE projects SET entrypoint = $1 WHERE id = $2"))
            .bind(&entrypoint)
            .bind(&id)
            .execute(&mut *transaction)
            .await
            .map_err(crate::http::server_errors::hidden)?;
    }
    transaction.commit().await.map_err(crate::http::server_errors::hidden)?;

    notify_devices(&state, &project.owner_id, DeviceEvent::project(&id)).await;

    crate::drive::activity::mark_project_edited(&state, &id, user_id_opt.as_deref()).await;
    Ok(Json(ProjectEntrypoint { entrypoint }))
}
