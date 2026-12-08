use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::StatusCode;

use super::ApiError;
use crate::accounts::sessions::ActiveSession;
use crate::accounts::signed_in::SignedInUser;
use crate::drive::projects::project_role;
use crate::drive::models::Project;
use crate::AppState;

pub struct Person(pub String);

impl FromRequestParts<AppState> for Person {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        if let Some(session) = parts.extensions.get::<ActiveSession>() {
            return Ok(Person(session.user_id.clone()));
        }
        let SignedInUser(user_id) = SignedInUser::from_request_parts(parts, state).await?;
        Ok(Person(user_id))
    }
}

pub struct ProjectAccess {
    pub project: Project,
    pub is_owner: bool,
}

impl ProjectAccess {
    pub fn require_owner(&self) -> Result<(), ApiError> {
        if self.is_owner {
            Ok(())
        } else {
            Err((StatusCode::FORBIDDEN, "Only the project owner can change the Git link".to_string()))
        }
    }
}

pub async fn editable_project(state: &AppState, project_id: &str, user_id: &str) -> Result<ProjectAccess, ApiError> {
    let (project, role) = project_role(state, project_id, &Some(user_id.to_string()))
        .await
        .ok_or((StatusCode::NOT_FOUND, "Project not found".to_string()))?;
    match role.as_str() {
        "owner" => Ok(ProjectAccess { project, is_owner: true }),
        "editor" => Ok(ProjectAccess { project, is_owner: false }),
        _ => Err((StatusCode::FORBIDDEN, "You need edit access to sync this project with Git".to_string())),
    }
}
