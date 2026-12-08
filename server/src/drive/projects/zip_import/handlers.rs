use axum::extract::{Multipart, State};
use axum::http::StatusCode;
use axum::Json;
use axum_extra::extract::cookie::SignedCookieJar;
use uuid::Uuid;

use super::policy::load_policy;
use super::{archive, declared_entrypoint, entrypoint, project_name, stored_files, ApiError, StoredFile};
use crate::db::sql;
use crate::desktop::devices::{notify_devices, DeviceEvent};
use crate::drive::models::Project;
use crate::sharing::access::require_owned_folder;
use crate::AppState;

struct Upload {
    name: String,
    bytes: Vec<u8>,
    folder_id: Option<String>,
}

fn bad_request(message: impl Into<String>) -> ApiError {
    (StatusCode::BAD_REQUEST, message.into())
}

async fn read_upload(mut multipart: Multipart) -> Result<Upload, ApiError> {
    let mut archive_file = None;
    let mut folder_id = None;
    while let Some(field) = multipart.next_field().await.map_err(|error| bad_request(error.to_string()))? {
        match field.name().unwrap_or_default() {
            "folder_id" => {
                let text = field.text().await.map_err(|error| bad_request(error.to_string()))?;
                folder_id = Some(text).filter(|id| !id.is_empty());
            }
            "file" => {
                let name = project_name(field.file_name());
                let bytes = field.bytes().await.map_err(|error| bad_request(error.to_string()))?.to_vec();
                archive_file = Some((name, bytes));
            }
            _ => {}
        }
    }
    let (name, bytes) = archive_file.ok_or_else(|| bad_request("Choose a ZIP file to import"))?;
    Ok(Upload { name, bytes, folder_id })
}

async fn insert_project(state: &AppState, owner_id: &str, upload: &Upload, entrypoint: &str, files: Vec<StoredFile>) -> Result<String, ApiError> {
    create_project(state, owner_id, &upload.folder_id, &upload.name, entrypoint, files).await
}

pub async fn create_project(state: &AppState, owner_id: &str, folder_id: &Option<String>, name: &str, entrypoint: &str, files: Vec<StoredFile>) -> Result<String, ApiError> {
    let project_id = Uuid::new_v4().to_string();
    let mut transaction = state.db.begin().await.map_err(crate::http::server_errors::hidden)?;
    sqlx::query(sql("INSERT INTO projects (id, owner_id, folder_id, name, entrypoint) VALUES ($1, $2, $3, $4, $5)"))
        .bind(&project_id)
        .bind(owner_id)
        .bind(folder_id)
        .bind(name)
        .bind(entrypoint)
        .execute(&mut *transaction)
        .await
        .map_err(crate::http::server_errors::hidden)?;
    for file in files {
        sqlx::query(sql("INSERT INTO project_files (id, project_id, path, kind, content, mime_type) VALUES ($1, $2, $3, $4, $5, $6)"))
            .bind(Uuid::new_v4().to_string())
            .bind(&project_id)
            .bind(&file.path)
            .bind(file.kind)
            .bind(file.content)
            .bind(file.mime_type)
            .execute(&mut *transaction)
            .await
            .map_err(crate::http::server_errors::hidden)?;
    }
    transaction.commit().await.map_err(crate::http::server_errors::hidden)?;
    Ok(project_id)
}

pub async fn import_zip(State(state): State<AppState>, jar: SignedCookieJar, multipart: Multipart) -> Result<Json<Project>, ApiError> {
    let user_id = jar
        .get("session_user_id")
        .map(|cookie| cookie.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;
    let policy = load_policy(&state).await;
    if !policy.enabled {
        return Err((StatusCode::FORBIDDEN, "ZIP import is turned off on this server".to_string()));
    }
    let mut upload = read_upload(multipart).await?;
    require_owned_folder(&state, &upload.folder_id, &user_id).await?;

    let bytes = std::mem::take(&mut upload.bytes);
    crate::integrations::virus_scan::check(&bytes, "The ZIP file").await?;
    let files = tokio::task::spawn_blocking(move || archive::unpack(bytes, &policy))
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "The archive could not be unpacked".to_string()))??;
    let declared = declared_entrypoint(&files).or_else(|| crate::drive::imports::latex_entrypoint(&files));
    let stored = stored_files(files);
    if stored.is_empty() {
        return Err(bad_request("The archive has no files that can be imported"));
    }

    let total_bytes: i64 = stored.iter().map(|file| file.content.len() as i64).sum();
    crate::accounts::storage::ensure_room(&state, &user_id, total_bytes).await?;
    let entrypoint = entrypoint(declared, &stored);
    let project_id = insert_project(&state, &user_id, &upload, &entrypoint, stored).await?;

    let project = sqlx::query_as::<_, Project>(sql("SELECT id, owner_id, folder_id, name, entrypoint, thumbnail_svg, public_role, created_at, updated_at FROM projects WHERE id = $1"))
        .bind(&project_id)
        .fetch_one(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?;
    notify_devices(&state, &user_id, DeviceEvent::structure()).await;
    Ok(Json(project))
}
