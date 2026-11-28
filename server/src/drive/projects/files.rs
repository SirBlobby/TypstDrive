use axum::{
    extract::{Path, State, Multipart},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use axum_extra::extract::cookie::SignedCookieJar;
use uuid::Uuid;

use crate::{
    drive::projects::paths::clean_project_path,
    desktop::devices::{notify_devices, DeviceEvent},
    models::{CreateProjectFileRequest, ProjectEntrypoint, ProjectFile, UpdateProjectFileRequest},
    AppState,
};
use crate::db::sql;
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
    .map_err(crate::server_errors::hidden)?;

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
    .map_err(crate::server_errors::hidden)?;

    let file = sqlx::query_as::<_, ProjectFile>(sql("SELECT id, project_id, path, kind, mime_type, created_at, updated_at FROM project_files WHERE id = $1"))
    .bind(&file_id)
    .fetch_one(&state.db)
    .await
    .map_err(crate::server_errors::hidden)?;

    notify_devices(&state, &project.owner_id, DeviceEvent::project(&id)).await;

    crate::drive::activity::mark_project_edited(&state, &id, user_id_opt.as_deref()).await;
    Ok(Json(file))
}

async fn uploaded_text_content(state: &AppState, project_id: &str, path: &str, text: &str) -> Vec<u8> {
    let existing = sqlx::query_as::<_, (String, String, Option<Vec<u8>>)>(sql("SELECT id, kind, content FROM project_files WHERE project_id = $1 AND path = $2"))
        .bind(project_id)
        .bind(path)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten();
    match existing {
        Some((file_id, kind, stored)) if kind == "text" => {
            let room = crate::realtime::live_documents::project_file_room(project_id, &file_id);
            crate::realtime::live_documents::store_text(state, &room, stored.as_deref(), text).await
        }
        _ => encode_text_blob(text),
    }
}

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

    let mut uploaded = vec![];

    while let Some(field) = multipart.next_field().await.map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))? {
        let path = clean_project_path(field.file_name().unwrap_or("unnamed"))?;
        let mime_type = field.content_type().unwrap_or("application/octet-stream").to_string();
        let data = field.bytes().await.map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?.to_vec();

        let (kind, content) = if is_text_path(&path) {
            let text = String::from_utf8_lossy(&data).to_string();
            ("text", uploaded_text_content(&state, &id, &path, &text).await)
        } else {
            ("binary", data)
        };

        let existing_size = crate::accounts::storage::project_file_size(&state, &id, &path).await;
        crate::accounts::storage::ensure_room(&state, &project.owner_id, content.len() as i64 - existing_size).await?;

        let _ = sqlx::query(
            sql("INSERT INTO project_files (id, project_id, path, kind, content, mime_type, updated_at) VALUES ($1, $2, $3, $4, $5, $6, $7) \
             ON CONFLICT (project_id, path) DO UPDATE SET content = excluded.content, kind = excluded.kind, mime_type = excluded.mime_type, updated_at = excluded.updated_at")
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&id)
        .bind(&path)
        .bind(kind)
        .bind(content)
        .bind(&mime_type)
        .bind(crate::db::timestamp_now())
        .execute(&state.db)
        .await
        .map_err(crate::server_errors::hidden)?;

        uploaded.push(path);
    }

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
    .map_err(crate::server_errors::hidden)?
    .ok_or((StatusCode::NOT_FOUND, "File not found".to_string()))?;

    let (kind, mime_type, content) = file;
    let bytes = content.unwrap_or_default();

    if kind == "binary" {
        Ok(crate::user_content::response(&mime_type, bytes))
    } else {
        Ok(crate::user_content::text_response(decode_text_blob(&bytes)))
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

    let mut transaction = state.db.begin().await.map_err(crate::server_errors::hidden)?;
    sqlx::query(sql("UPDATE project_files SET path = $1 WHERE id = $2 AND project_id = $3"))
        .bind(&path)
        .bind(&file_id)
        .bind(&id)
        .execute(&mut *transaction)
        .await
        .map_err(crate::server_errors::hidden)?;

    let entrypoint = if old_path == project.entrypoint { path } else { project.entrypoint.clone() };
    if entrypoint != project.entrypoint {
        sqlx::query(sql("UPDATE projects SET entrypoint = $1 WHERE id = $2"))
            .bind(&entrypoint)
            .bind(&id)
            .execute(&mut *transaction)
            .await
            .map_err(crate::server_errors::hidden)?;
    }
    transaction.commit().await.map_err(crate::server_errors::hidden)?;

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
        .map_err(crate::server_errors::hidden)?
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

    let mut transaction = state.db.begin().await.map_err(crate::server_errors::hidden)?;
    sqlx::query(sql("DELETE FROM project_files WHERE id = $1 AND project_id = $2"))
        .bind(&file_id)
        .bind(&id)
        .execute(&mut *transaction)
        .await
        .map_err(crate::server_errors::hidden)?;

    let entrypoint = if old_path == project.entrypoint {
        let remaining_paths: Vec<String> = sqlx::query_as::<_, (String,)>(sql("SELECT path FROM project_files WHERE project_id = $1"))
            .bind(&id)
            .fetch_all(&mut *transaction)
            .await
            .map_err(crate::server_errors::hidden)?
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
            .map_err(crate::server_errors::hidden)?;
    }
    transaction.commit().await.map_err(crate::server_errors::hidden)?;

    notify_devices(&state, &project.owner_id, DeviceEvent::project(&id)).await;

    crate::drive::activity::mark_project_edited(&state, &id, user_id_opt.as_deref()).await;
    Ok(Json(ProjectEntrypoint { entrypoint }))
}
