use axum::http::StatusCode;

use super::{ApiError, FontScope};
use crate::AppState;

pub const SERVER_LIBRARY: &str = "server";
pub const PERSONAL_LIBRARY: &str = "me";

pub struct LibraryAccess {
    pub scope: FontScope,
    pub can_edit: bool,
}

impl LibraryAccess {
    pub fn require_edit(&self) -> Result<(), ApiError> {
        if self.can_edit {
            return Ok(());
        }
        let message = match self.scope {
            FontScope::Server => "Only administrators can change the server's fonts",
            FontScope::Account(_) => "Only the team's owners and admins can change its fonts",
        };
        Err((StatusCode::FORBIDDEN, message.to_string()))
    }
}

pub async fn resolve(state: &AppState, user_id: &str, library: &str) -> Result<LibraryAccess, ApiError> {
    match library {
        SERVER_LIBRARY => Ok(LibraryAccess {
            scope: FontScope::Server,
            can_edit: crate::packages::policy::is_admin(state, user_id).await?,
        }),
        PERSONAL_LIBRARY => Ok(LibraryAccess { scope: FontScope::Account(user_id.to_string()), can_edit: true }),
        team_id => {
            let role = crate::teams::require_role(state, team_id, user_id).await?;
            Ok(LibraryAccess { scope: FontScope::Account(team_id.to_string()), can_edit: role.can_manage_members() })
        }
    }
}

pub async fn can_read(state: &AppState, user_id: &str, scope: &FontScope) -> bool {
    match scope {
        FontScope::Server => true,
        FontScope::Account(account_id) if account_id == user_id => true,
        FontScope::Account(account_id) => crate::teams::membership(state, account_id, user_id).await.is_some(),
    }
}
