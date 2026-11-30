use axum::{
    extract::{Multipart, Path, Query, State},
    http::StatusCode,
    Json,
};
use axum_extra::extract::cookie::SignedCookieJar;
use uuid::Uuid;

use crate::{
    sharing::access::{require_folder_access, require_owned_folder},
    compile::latex,
    drive::projects::{encode_text_blob, is_text_path, paths::clean_project_path, project_role},
    desktop::devices::{notify_devices, DeviceEvent},
    models::{CreateProjectRequest, Project, UpdateProjectRequest},
    AppState,
};
use crate::db::sql;

fn default_manifest(name: &str) -> String {
    format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nentrypoint = \"main.typ\"\nauthors = [\"Anonymous\"]\nlicense = \"MIT\"\ndescription = \"\"\n"
    )
}

fn slugify(name: &str) -> String {
    let slug: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let trimmed = slug.trim_matches('-').replace("--", "-");
    if trimmed.is_empty() {
        "my-project".to_string()
    } else {
        trimmed
    }
}

#[derive(serde::Deserialize)]
pub struct ListProjectsQuery {
    pub folder_id: Option<String>,
}

pub async fn list_projects(
    Query(query): Query<ListProjectsQuery>,
    State(state): State<AppState>,
    jar: SignedCookieJar,
) -> Result<Json<Vec<Project>>, (StatusCode, String)> {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;

    let projects = if let Some(folder_id) = query.folder_id {
        require_folder_access(&state, &folder_id, &user_id).await?;
        sqlx::query_as::<_, Project>(
            sql("SELECT id, owner_id, folder_id, name, entrypoint, thumbnail_svg, public_role, created_at, updated_at, CAST((SELECT COALESCE(SUM(LENGTH(f.content)), 0) FROM project_files f WHERE f.project_id = projects.id) AS BIGINT) AS size_bytes FROM projects WHERE folder_id = $1 AND owner_id = (SELECT f.owner_id FROM folders f WHERE f.id = $2) AND deleted_at IS NULL ORDER BY updated_at DESC")
        )
        .bind(&folder_id)
        .bind(&folder_id)
        .fetch_all(&state.db)
        .await
    } else {
        sqlx::query_as::<_, Project>(
            sql("SELECT id, owner_id, folder_id, name, entrypoint, thumbnail_svg, public_role, created_at, updated_at, CAST((SELECT COALESCE(SUM(LENGTH(f.content)), 0) FROM project_files f WHERE f.project_id = projects.id) AS BIGINT) AS size_bytes FROM projects WHERE owner_id = $1 AND folder_id IS NULL AND deleted_at IS NULL ORDER BY updated_at DESC")
        )
        .bind(&user_id)
        .fetch_all(&state.db)
        .await
    }
    .map_err(crate::server_errors::hidden)?;

    Ok(Json(projects))
}

pub async fn list_shared_projects(
    State(state): State<AppState>,
    jar: SignedCookieJar,
) -> Result<Json<Vec<Project>>, (StatusCode, String)> {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;

    let projects = sqlx::query_as::<_, Project>(
        sql("SELECT p.id, p.owner_id, p.folder_id, p.name, p.entrypoint, p.thumbnail_svg, \
         p.public_role, p.created_at, p.updated_at, c.role as effective_role \
         FROM projects p \
         INNER JOIN project_collaborators c ON c.project_id = p.id AND c.user_id = $1 \
         WHERE p.deleted_at IS NULL ORDER BY p.updated_at DESC")
    )
    .bind(&user_id)
    .fetch_all(&state.db)
    .await
    .map_err(crate::server_errors::hidden)?;

    Ok(Json(projects))
}

pub async fn create_project(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    Json(payload): Json<CreateProjectRequest>,
) -> Result<Json<Project>, (StatusCode, String)> {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;
    require_owned_folder(&state, &payload.folder_id, &user_id).await?;

    let project_id = Uuid::new_v4().to_string();
    let language = latex::parse_language(payload.language.as_deref())?;
    let entrypoint = latex::project_entrypoint(language);

    sqlx::query(sql("INSERT INTO projects (id, owner_id, folder_id, name, entrypoint) VALUES ($1, $2, $3, $4, $5)"))
    .bind(&project_id)
    .bind(&user_id)
    .bind(&payload.folder_id)
    .bind(&payload.name)
    .bind(entrypoint)
    .execute(&state.db)
    .await
    .map_err(crate::server_errors::hidden)?;

    let project = sqlx::query_as::<_, Project>(sql("SELECT id, owner_id, folder_id, name, entrypoint, thumbnail_svg, public_role, created_at, updated_at FROM projects WHERE id = $1"))
    .bind(&project_id)
    .fetch_one(&state.db)
    .await
    .map_err(crate::server_errors::hidden)?;

    let seeds = if language == latex::LATEX_LANGUAGE {
        vec![(latex::LATEX_PROJECT_ENTRYPOINT, latex::LATEX_STARTER.to_string())]
    } else {
        vec![
            ("typst.toml", default_manifest(&slugify(&payload.name))),
            (latex::TYPST_PROJECT_ENTRYPOINT, "= New Project\n\nStart writing here.\n".to_string()),
        ]
    };
    for (path, content) in seeds {
        let _ = sqlx::query(
            sql("INSERT INTO project_files (id, project_id, path, kind, content, mime_type) VALUES ($1, $2, $3, 'text', $4, 'text/plain')")
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&project_id)
        .bind(path)
        .bind(encode_text_blob(&content))
        .execute(&state.db)
        .await;
    }

    Ok(Json(project))
}

pub async fn get_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
    jar: SignedCookieJar,
) -> Result<Json<Project>, (StatusCode, String)> {
    let user_id_opt = jar.get("session_user_id").map(|c| c.value().to_string());

    let (mut project, role) = project_role(&state, &id, &user_id_opt)
        .await
        .ok_or((StatusCode::UNAUTHORIZED, "Unauthorized".to_string()))?;

    project.effective_role = Some(role);
    Ok(Json(project))
}

pub async fn update_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
    jar: SignedCookieJar,
    Json(payload): Json<UpdateProjectRequest>,
) -> Result<Json<Project>, (StatusCode, String)> {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;

    let mut project = sqlx::query_as::<_, Project>(
        sql("SELECT id, owner_id, folder_id, name, entrypoint, thumbnail_svg, public_role, created_at, updated_at FROM projects WHERE id = $1 AND owner_id = $2 AND deleted_at IS NULL")
    )
    .bind(&id)
    .bind(&user_id)
    .fetch_optional(&state.db)
    .await
    .map_err(crate::server_errors::hidden)?
    .ok_or((StatusCode::NOT_FOUND, "Project not found".to_string()))?;

    if let Some(name) = payload.name {
        project.name = name;
    }
    if let Some(entrypoint) = payload.entrypoint {
        project.entrypoint = clean_project_path(&entrypoint)?;
    }
    if let Some(folder_id) = payload.folder_id {
        require_owned_folder(&state, &Some(folder_id.clone()), &user_id).await?;
        project.folder_id = if folder_id.is_empty() { None } else { Some(folder_id) };
    }
    if let Some(public_role) = payload.public_role {
        project.public_role = crate::sharing::links::parse_public_role(&public_role)?;
    }

    sqlx::query(sql("UPDATE projects SET name = $1, entrypoint = $2, folder_id = $3, public_role = $4, updated_at = $5 WHERE id = $6 AND owner_id = $7"))
    .bind(&project.name)
    .bind(&project.entrypoint)
    .bind(&project.folder_id)
    .bind(&project.public_role)
    .bind(crate::db::timestamp_now())
    .bind(&id)
    .bind(&user_id)
    .execute(&state.db)
    .await
    .map_err(crate::server_errors::hidden)?;

    let project = sqlx::query_as::<_, Project>(sql("SELECT id, owner_id, folder_id, name, entrypoint, thumbnail_svg, public_role, created_at, updated_at FROM projects WHERE id = $1 AND owner_id = $2 AND deleted_at IS NULL"))
    .bind(&id)
    .bind(&user_id)
    .fetch_one(&state.db)
    .await
    .map_err(crate::server_errors::hidden)?;

    crate::sharing::access::revalidate_resource(&state, crate::sharing::access::Resource::Project(id.clone())).await;
    notify_devices(&state, &user_id, DeviceEvent::structure()).await;

    Ok(Json(project))
}

pub async fn delete_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
    jar: SignedCookieJar,
    session: Option<axum::Extension<crate::accounts::sessions::ActiveSession>>,
) -> Result<StatusCode, (StatusCode, String)> {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;
    let deleted_by = session.map(|axum::Extension(active)| active.user_id).unwrap_or_else(|| user_id.clone());
    crate::trash::move_to_trash(&state, crate::trash::TrashKind::Project, &id, &user_id, &deleted_by).await?;
    notify_devices(&state, &user_id, DeviceEvent::structure()).await;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn import_project_from_zip(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    mut multipart: Multipart,
) -> Result<Json<Project>, (StatusCode, String)> {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;

    let mut zip_bytes: Option<Vec<u8>> = None;
    let mut zip_name = String::from("Imported Project");
    let mut folder_id: Option<String> = None;

    while let Some(field) = multipart.next_field().await.map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))? {
        match field.name().unwrap_or("") {
            "folder_id" => {
                let text = field.text().await.map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
                if !text.is_empty() { folder_id = Some(text); }
            }
            "file" => {
                if let Some(fname) = field.file_name() {
                    let raw = fname.to_string();
                    zip_name = raw.strip_suffix(".zip").unwrap_or(&raw).to_string();
                    if zip_name.is_empty() { zip_name = "Imported Project".to_string(); }
                }
                let data = field.bytes().await.map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
                zip_bytes = Some(data.to_vec());
            }
            _ => {}
        }
    }

    let zip_bytes = zip_bytes.ok_or((StatusCode::BAD_REQUEST, "No zip file provided".to_string()))?;

    require_owned_folder(&state, &folder_id, &user_id).await?;

    // Extract entries in a blocking thread (zip crate is sync).
    const MAX_ZIP_ENTRIES: usize = 1000;
    const MAX_ENTRY_BYTES: u64 = 50 * 1024 * 1024; // 50 MB per entry
    const MAX_TOTAL_BYTES: u64 = 256 * 1024 * 1024; // 256 MB total
    type Entries = Vec<(String, Vec<u8>)>;
    let entries: Entries = tokio::task::spawn_blocking(move || -> Result<Entries, (StatusCode, String)> {
        let cursor = std::io::Cursor::new(zip_bytes);
        let mut archive = zip::ZipArchive::new(cursor)
            .map_err(|e| (StatusCode::BAD_REQUEST, format!("Invalid zip: {e}")))?;
        if archive.len() > MAX_ZIP_ENTRIES {
            return Err((StatusCode::PAYLOAD_TOO_LARGE, format!("Zip has too many files (max {MAX_ZIP_ENTRIES})")));
        }
        let mut raw: Entries = Vec::new();
        let mut total_bytes: u64 = 0;
        for i in 0..archive.len() {
            let entry = archive.by_index(i)
                .map_err(|e| (StatusCode::BAD_REQUEST, format!("Zip read error: {e}")))?;
            if entry.is_dir() { continue; }
            let path = entry.name()
                .map_err(|e| (StatusCode::BAD_REQUEST, format!("Zip path error: {e}")))?
                .to_string();
            if path.contains("..") || path.starts_with('/') { continue; }
            let mut data = Vec::new();
            use std::io::Read;
            // Read one extra byte beyond the limit to detect oversized entries.
            entry.take(MAX_ENTRY_BYTES + 1).read_to_end(&mut data)
                .map_err(|e| (StatusCode::BAD_REQUEST, format!("Zip entry read error: {e}")))?;
            if data.len() as u64 > MAX_ENTRY_BYTES {
                return Err((StatusCode::PAYLOAD_TOO_LARGE, "Zip entry exceeds size limit".to_string()));
            }
            total_bytes += data.len() as u64;
            if total_bytes > MAX_TOTAL_BYTES {
                return Err((StatusCode::PAYLOAD_TOO_LARGE, "Zip archive is too large".to_string()));
            }
            raw.push((path, data));
        }
        // Strip a common top-level directory prefix (e.g. GitHub archive downloads).
        let prefix = raw.first()
            .and_then(|(p, _)| p.split_once('/'))
            .map(|(top, _)| format!("{top}/"))
            .filter(|pre| raw.iter().all(|(p, _)| p.starts_with(pre.as_str())));
        let entries = raw.into_iter()
            .map(|(p, d)| (prefix.as_deref().map(|pre| p.strip_prefix(pre).unwrap_or(&p).to_string()).unwrap_or(p), d))
            .filter(|(p, _)| !p.is_empty())
            .collect();
        Ok(entries)
    })
    .await
    .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "Zip processing failed".to_string()))??;

    // Encode all entries and compute total storage needed.
    let prepared: Vec<(String, &str, Vec<u8>, &str)> = entries.iter()
        .filter_map(|(raw_path, data)| {
            let path = clean_project_path(raw_path).ok()?;
            let (kind, content, mime): (&str, Vec<u8>, &str) = if is_text_path(&path) {
                ("text", encode_text_blob(&String::from_utf8_lossy(data)), "text/plain")
            } else {
                ("binary", data.clone(), "application/octet-stream")
            };
            Some((path, kind, content, mime))
        })
        .collect();

    let total_bytes: i64 = prepared.iter().map(|(_, _, c, _)| c.len() as i64).sum();
    crate::accounts::storage::ensure_room(&state, &user_id, total_bytes).await?;

    let entrypoint = prepared.iter()
        .find(|(p, _, _, _)| p == "main.typ")
        .or_else(|| prepared.iter().find(|(p, _, _, _)| p.ends_with(".typ")))
        .map(|(p, _, _, _)| p.clone())
        .unwrap_or_else(|| "main.typ".to_string());

    let project_id = Uuid::new_v4().to_string();
    sqlx::query(sql("INSERT INTO projects (id, owner_id, folder_id, name, entrypoint) VALUES ($1, $2, $3, $4, $5)"))
        .bind(&project_id)
        .bind(&user_id)
        .bind(&folder_id)
        .bind(&zip_name)
        .bind(&entrypoint)
        .execute(&state.db)
        .await
        .map_err(crate::server_errors::hidden)?;

    for (path, kind, content, mime) in &prepared {
        let _ = sqlx::query(sql("INSERT INTO project_files (id, project_id, path, kind, content, mime_type) VALUES ($1, $2, $3, $4, $5, $6)"))
            .bind(Uuid::new_v4().to_string())
            .bind(&project_id)
            .bind(path)
            .bind(*kind)
            .bind(content)
            .bind(*mime)
            .execute(&state.db)
            .await;
    }

    let project = sqlx::query_as::<_, Project>(sql("SELECT id, owner_id, folder_id, name, entrypoint, thumbnail_svg, public_role, created_at, updated_at FROM projects WHERE id = $1"))
        .bind(&project_id)
        .fetch_one(&state.db)
        .await
        .map_err(crate::server_errors::hidden)?;

    notify_devices(&state, &user_id, DeviceEvent::structure()).await;

    Ok(Json(project))
}
