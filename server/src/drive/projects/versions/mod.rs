mod history;
mod restore;
mod retention;
mod snapshot;

pub use history::save_when_leaving;
pub use retention::prune_all_projects;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Serialize;

use crate::accounts::signed_in::SignedInUser;
use crate::db::sql;
use crate::drive::documents::versions::{clean_label, RenameVersionRequest, SaveVersionRequest, KIND_MANUAL};
use crate::models::Project;
use crate::sharing::access;
use crate::AppState;
use history::{NewProjectVersion, ProjectVersionView};
use snapshot::SnapshotFile;

type ApiError = (StatusCode, String);

#[derive(Serialize)]
pub struct SaveProjectVersionResponse {
    pub created: bool,
    pub version: Option<ProjectVersionView>,
}

#[derive(Serialize)]
pub struct SnapshotFileView {
    pub path: String,
    pub kind: String,
    pub size: usize,
    pub content_hash: String,
    pub text: Option<String>,
}

fn internal_error(error: sqlx::Error) -> ApiError {
    crate::server_errors::hidden(error)
}

fn version_not_found() -> ApiError {
    (StatusCode::NOT_FOUND, "Version not found".to_string())
}

fn file_views(files: Vec<SnapshotFile>) -> Vec<SnapshotFileView> {
    files
        .into_iter()
        .map(|file| {
            let text = (!file.is_binary()).then(|| String::from_utf8_lossy(&file.content).into_owned());
            SnapshotFileView { size: file.content.len(), text, path: file.path, kind: file.kind, content_hash: file.content_hash }
        })
        .collect()
}

async fn readable_project(state: &AppState, project_id: &str, user_id: &str) -> Result<Project, ApiError> {
    access::project_access(state, project_id, &Some(user_id.to_string()))
        .await
        .map(|(project, _)| project)
        .ok_or_else(access::forbidden)
}

async fn editable_project(state: &AppState, project_id: &str, user_id: &str) -> Result<Project, ApiError> {
    let (project, role) = access::project_access(state, project_id, &Some(user_id.to_string()))
        .await
        .ok_or((StatusCode::NOT_FOUND, "Project not found".to_string()))?;
    if role.can_edit() {
        Ok(project)
    } else {
        Err((StatusCode::FORBIDDEN, "Only editors can change version history".to_string()))
    }
}

pub async fn get_versions(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    SignedInUser(user_id): SignedInUser,
) -> Result<Json<Vec<ProjectVersionView>>, ApiError> {
    readable_project(&state, &project_id, &user_id).await?;
    Ok(Json(history::list_versions(&state, &project_id).await.map_err(internal_error)?))
}

pub async fn create_version(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    SignedInUser(user_id): SignedInUser,
    Json(payload): Json<SaveVersionRequest>,
) -> Result<Json<SaveProjectVersionResponse>, ApiError> {
    editable_project(&state, &project_id, &user_id).await?;
    let current = snapshot::capture(&state, &project_id).await.map_err(internal_error)?;
    let label = clean_label(payload.label);
    let new_version = NewProjectVersion { project_id: &project_id, author_id: &user_id, kind: KIND_MANUAL, label: label.as_deref() };
    let created_id = history::save_version(&state, new_version, &current).await.map_err(internal_error)?;

    let version = match &created_id {
        Some(version_id) => history::find_version(&state, &project_id, version_id).await.map_err(internal_error)?,
        None => None,
    };
    Ok(Json(SaveProjectVersionResponse { created: created_id.is_some(), version }))
}

pub async fn rename_version(
    State(state): State<AppState>,
    Path((project_id, version_id)): Path<(String, String)>,
    SignedInUser(user_id): SignedInUser,
    Json(payload): Json<RenameVersionRequest>,
) -> Result<StatusCode, ApiError> {
    editable_project(&state, &project_id, &user_id).await?;
    let result = sqlx::query(sql("UPDATE project_versions SET label = $1 WHERE id = $2 AND project_id = $3"))
        .bind(clean_label(payload.label))
        .bind(&version_id)
        .bind(&project_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    if result.rows_affected() == 0 {
        return Err(version_not_found());
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn restore_version(
    State(state): State<AppState>,
    Path((project_id, version_id)): Path<(String, String)>,
    SignedInUser(user_id): SignedInUser,
) -> Result<StatusCode, ApiError> {
    let project = editable_project(&state, &project_id, &user_id).await?;
    restore::restore(&state, &project, &version_id, &user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_version_files(
    State(state): State<AppState>,
    Path((project_id, version_id)): Path<(String, String)>,
    SignedInUser(user_id): SignedInUser,
) -> Result<Json<Vec<SnapshotFileView>>, ApiError> {
    readable_project(&state, &project_id, &user_id).await?;
    let version = history::find_row(&state, &project_id, &version_id)
        .await
        .map_err(internal_error)?
        .ok_or_else(version_not_found)?;
    let files = snapshot::load_version_files(&state, &version.id).await.map_err(internal_error)?;
    Ok(Json(file_views(files)))
}

pub async fn get_current_files(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    SignedInUser(user_id): SignedInUser,
) -> Result<Json<Vec<SnapshotFileView>>, ApiError> {
    readable_project(&state, &project_id, &user_id).await?;
    let current = snapshot::capture(&state, &project_id).await.map_err(internal_error)?;
    Ok(Json(file_views(current.files)))
}
