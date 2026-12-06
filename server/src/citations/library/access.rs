use axum::http::StatusCode;

use crate::citations::ApiError;
use crate::AppState;

pub const PERSONAL_LIBRARY: &str = "me";

pub struct LibraryAccess {
    pub account_id: String,
    pub can_edit: bool,
}

impl LibraryAccess {
    pub fn require_edit(&self) -> Result<(), ApiError> {
        if self.can_edit {
            Ok(())
        } else {
            Err((StatusCode::FORBIDDEN, "Viewers cannot change the team's references".to_string()))
        }
    }
}

pub async fn resolve(state: &AppState, user_id: &str, library: &str) -> Result<LibraryAccess, ApiError> {
    if library == PERSONAL_LIBRARY || library == user_id {
        return Ok(LibraryAccess { account_id: user_id.to_string(), can_edit: true });
    }
    let role = crate::teams::require_role(state, library, user_id).await?;
    Ok(LibraryAccess { account_id: library.to_string(), can_edit: role.can_change_content() })
}

pub async fn can_read(state: &AppState, user_id: &str, account_id: &str) -> bool {
    account_id == user_id || crate::teams::membership(state, account_id, user_id).await.is_some()
}
