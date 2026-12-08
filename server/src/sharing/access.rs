use axum::http::StatusCode;

use crate::drive::models::{Document, Project};
use crate::AppState;
use crate::db::sql;

pub use crate::sharing::live_sessions::{
    register_session, revalidate_local, revalidate_resource, revoke_device_sessions, revoke_device_sessions_local, revoke_user_sessions,
    revoke_user_sessions_local, unregister_session,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessRole {
    Owner,
    Editor,
    Suggester,
    Viewer,
}

impl AccessRole {
    pub fn from_share_role(role: &str) -> Option<Self> {
        match role {
            "editor" => Some(Self::Editor),
            "suggester" => Some(Self::Suggester),
            "viewer" => Some(Self::Viewer),
            _ => None,
        }
    }

    pub fn can_edit(self) -> bool {
        matches!(self, Self::Owner | Self::Editor)
    }

    pub fn can_suggest(self) -> bool {
        matches!(self, Self::Owner | Self::Editor | Self::Suggester)
    }

    pub fn can_comment(self) -> bool {
        self.can_suggest()
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Editor => "editor",
            Self::Suggester => "suggester",
            Self::Viewer => "viewer",
        }
    }

    fn rank(self) -> u8 {
        match self {
            Self::Owner => 3,
            Self::Editor => 2,
            Self::Suggester => 1,
            Self::Viewer => 0,
        }
    }
}

pub fn strongest_role(first: Option<AccessRole>, second: Option<AccessRole>) -> Option<AccessRole> {
    match (first, second) {
        (Some(a), Some(b)) => Some(if a.rank() >= b.rank() { a } else { b }),
        (role, None) | (None, role) => role,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Resource {
    Document(String),
    Project(String),
}

pub fn forbidden() -> (StatusCode, String) {
    (StatusCode::FORBIDDEN, "You do not have access to this item".to_string())
}

pub async fn folder_role(state: &AppState, folder_id: &str, user_id: &Option<String>) -> Option<AccessRole> {
    let uid = user_id.as_ref()?;
    let ancestors = sqlx::query_as::<_, (String, Option<String>)>(
        sql("WITH RECURSIVE ancestors(id, parent_id, owner_id) AS ( \
             SELECT id, parent_id, owner_id FROM folders WHERE id = $1 AND deleted_at IS NULL \
             UNION ALL SELECT f.id, f.parent_id, f.owner_id FROM folders f \
             INNER JOIN ancestors a ON f.id = a.parent_id AND f.owner_id = a.owner_id \
         ) SELECT a.owner_id, c.role FROM ancestors a \
         LEFT JOIN folder_collaborators c ON c.folder_id = a.id AND c.user_id = $2")
    )
    .bind(folder_id)
    .bind(uid)
    .fetch_all(&state.db)
    .await
    .ok()?;

    if ancestors.iter().any(|(owner_id, _)| owner_id == uid) {
        return Some(AccessRole::Owner);
    }
    let team_role = match ancestors.first() {
        Some((owner_id, _)) => crate::teams::content_role(state, owner_id, uid).await,
        None => None,
    };
    ancestors
        .iter()
        .filter_map(|(_, role)| role.as_deref().and_then(AccessRole::from_share_role))
        .fold(team_role, |best, role| strongest_role(best, Some(role)))
}

pub async fn folder_owner(state: &AppState, folder_id: &str) -> Option<String> {
    sqlx::query_as::<_, (String,)>(sql("SELECT owner_id FROM folders WHERE id = $1 AND deleted_at IS NULL"))
        .bind(folder_id)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten()
        .map(|(owner_id,)| owner_id)
}

pub async fn inherited_role(
    state: &AppState,
    folder_id: &Option<String>,
    item_owner_id: &str,
    user_id: &Option<String>,
) -> Option<AccessRole> {
    let folder_id = folder_id.as_deref()?;
    if folder_owner(state, folder_id).await.as_deref() != Some(item_owner_id) {
        return None;
    }
    folder_role(state, folder_id, user_id).await.map(|role| match role {
        AccessRole::Owner => AccessRole::Editor,
        other => other,
    })
}

pub async fn require_owned_folder(
    state: &AppState,
    folder_id: &Option<String>,
    user_id: &str,
) -> Result<(), (StatusCode, String)> {
    let Some(folder_id) = folder_id.as_deref().filter(|id| !id.is_empty()) else {
        return Ok(());
    };
    if folder_owner(state, folder_id).await.as_deref() == Some(user_id) {
        Ok(())
    } else {
        Err((StatusCode::NOT_FOUND, "Folder not found".to_string()))
    }
}

pub async fn require_folder_access(
    state: &AppState,
    folder_id: &str,
    user_id: &str,
) -> Result<AccessRole, (StatusCode, String)> {
    folder_role(state, folder_id, &Some(user_id.to_string()))
        .await
        .ok_or((StatusCode::NOT_FOUND, "Folder not found".to_string()))
}

pub async fn document_role(
    state: &AppState,
    document_id: &str,
    user_id: &Option<String>,
) -> Option<(Document, AccessRole)> {
    let document = sqlx::query_as::<_, Document>(
        sql("SELECT id, owner_id, folder_id, title, thumbnail_svg, public_role, link_password_hash, link_expires_at, created_at, updated_at, language FROM documents WHERE id = $1 AND deleted_at IS NULL")
    )
    .bind(document_id)
    .fetch_optional(&state.db)
    .await
    .ok()??;

    let mut role = None;
    if let Some(uid) = user_id {
        if &document.owner_id == uid {
            return Some((document, AccessRole::Owner));
        }
        role = sqlx::query_as::<_, (String,)>(
            sql("SELECT role FROM collaborators WHERE document_id = $1 AND user_id = $2")
        )
        .bind(document_id)
        .bind(uid)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten()
        .and_then(|(role,)| AccessRole::from_share_role(&role));
        role = strongest_role(role, inherited_role(state, &document.folder_id, &document.owner_id, user_id).await);
        role = strongest_role(role, crate::teams::content_role(state, &document.owner_id, uid).await);
    }

    let public_role = crate::sharing::links::public_access(
        &document.id,
        document.public_role.as_deref(),
        document.link_password_hash.as_deref(),
        document.link_expires_at.as_deref(),
    );
    strongest_role(role, public_role).map(|role| (document, role))
}

pub async fn project_access(
    state: &AppState,
    project_id: &str,
    user_id: &Option<String>,
) -> Option<(Project, AccessRole)> {
    let (project, role) = crate::drive::projects::project_role(state, project_id, user_id).await?;
    let role = if role == "owner" {
        AccessRole::Owner
    } else {
        AccessRole::from_share_role(&role)?
    };
    Some((project, role))
}

pub(crate) async fn current_role(state: &AppState, resource: &Resource, user_id: &Option<String>) -> Option<AccessRole> {
    match resource {
        Resource::Document(id) => document_role(state, id, user_id).await.map(|(_, role)| role),
        Resource::Project(id) => project_access(state, id, user_id).await.map(|(_, role)| role),
    }
}
