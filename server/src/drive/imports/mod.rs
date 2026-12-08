mod notion;
mod word;

use axum::extract::{Multipart, State};
use axum::http::StatusCode;
use axum::Json;
use axum_extra::extract::cookie::SignedCookieJar;

use crate::db::sql;
use crate::desktop::devices::{notify_devices, DeviceEvent};
use crate::drive::models::Project;
use crate::drive::projects::zip_import::handlers::create_project;
use crate::drive::projects::zip_import::policy::load_policy;
use crate::drive::projects::zip_import::{project_name, stored_files, ArchiveFile};
use crate::sharing::access::require_owned_folder;
use crate::AppState;

type ApiError = (StatusCode, String);

const DOCUMENT_CLASS: &[u8] = b"\\documentclass";

pub fn latex_entrypoint(files: &[ArchiveFile]) -> Option<String> {
    let mut candidates: Vec<&ArchiveFile> = files
        .iter()
        .filter(|file| file.path.to_lowercase().ends_with(".tex"))
        .filter(|file| file.data.windows(DOCUMENT_CLASS.len()).any(|window| window == DOCUMENT_CLASS))
        .collect();
    candidates.sort_by_key(|file| (!file.path.eq_ignore_ascii_case("main.tex"), file.path.matches('/').count(), file.path.to_lowercase()));
    candidates.first().map(|file| file.path.clone())
}

struct ImportUpload {
    file_name: String,
    bytes: Vec<u8>,
    folder_id: Option<String>,
    language: String,
}

fn bad_request(message: impl Into<String>) -> ApiError {
    (StatusCode::BAD_REQUEST, message.into())
}

async fn read_upload(mut multipart: Multipart) -> Result<ImportUpload, ApiError> {
    let mut upload = ImportUpload { file_name: String::new(), bytes: Vec::new(), folder_id: None, language: "typst".to_string() };
    while let Some(field) = multipart.next_field().await.map_err(|error| bad_request(error.to_string()))? {
        match field.name().unwrap_or_default() {
            "folder_id" => upload.folder_id = Some(field.text().await.map_err(|error| bad_request(error.to_string()))?).filter(|id| !id.is_empty()),
            "language" => upload.language = field.text().await.map_err(|error| bad_request(error.to_string()))?,
            "file" => {
                upload.file_name = field.file_name().unwrap_or("Imported").to_string();
                upload.bytes = field.bytes().await.map_err(|error| bad_request(error.to_string()))?.to_vec();
            }
            _ => {}
        }
    }
    if upload.bytes.is_empty() {
        return Err(bad_request("Choose a file to import"));
    }
    if upload.language != "typst" && upload.language != "latex" {
        return Err(bad_request("Import into Typst or LaTeX"));
    }
    Ok(upload)
}

pub async fn import_as_project(State(state): State<AppState>, jar: SignedCookieJar, multipart: Multipart) -> Result<Json<Project>, ApiError> {
    let user_id = jar
        .get("session_user_id")
        .map(|cookie| cookie.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;
    let upload = read_upload(multipart).await?;
    require_owned_folder(&state, &upload.folder_id, &user_id).await?;
    crate::integrations::virus_scan::check(&upload.bytes, &upload.file_name).await?;

    let lower = upload.file_name.to_lowercase();
    let (files, entrypoint) = if lower.ends_with(".docx") {
        word::project_files(upload.bytes.clone(), &upload.language).await?
    } else if lower.ends_with(".zip") {
        let policy = load_policy(&state).await;
        if !policy.enabled {
            return Err((StatusCode::FORBIDDEN, "ZIP import is turned off on this server".to_string()));
        }
        notion::project_files(upload.bytes.clone(), policy).await?
    } else {
        return Err(bad_request("Import a Word file (.docx) or a Notion export (.zip)"));
    };

    let stored = stored_files(files);
    let total_bytes: i64 = stored.iter().map(|file| file.content.len() as i64).sum();
    crate::accounts::storage::ensure_room(&state, &user_id, total_bytes).await?;
    let name = project_name(Some(upload.file_name.trim_end_matches(".docx").trim_end_matches(".DOCX")));
    let project_id = create_project(&state, &user_id, &upload.folder_id, &name, &entrypoint, stored).await?;
    let project = sqlx::query_as::<_, Project>(sql(
        "SELECT id, owner_id, folder_id, name, entrypoint, thumbnail_svg, public_role, created_at, updated_at FROM projects WHERE id = $1",
    ))
    .bind(&project_id)
    .fetch_one(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;
    notify_devices(&state, &user_id, DeviceEvent::structure()).await;
    Ok(Json(project))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str, text: &str) -> ArchiveFile {
        ArchiveFile { path: path.to_string(), data: text.as_bytes().to_vec() }
    }

    #[test]
    fn picks_the_file_with_documentclass() {
        let files = vec![file("chapters/intro.tex", "\\section{Intro}"), file("thesis.tex", "\\documentclass{article}"), file("refs.bib", "")];
        assert_eq!(latex_entrypoint(&files).as_deref(), Some("thesis.tex"));
        assert_eq!(latex_entrypoint(&[file("a.typ", "")]), None);
    }
}
