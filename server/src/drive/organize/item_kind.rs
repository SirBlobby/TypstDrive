use axum::http::StatusCode;

use crate::db::sql;
use crate::sharing::members::{has_access, ShareKind};
use crate::AppState;

type ApiError = (StatusCode, String);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    Document,
    Project,
    Folder,
    File,
}

impl ItemKind {
    pub fn parse(kind: &str) -> Result<Self, ApiError> {
        match kind {
            "document" => Ok(Self::Document),
            "project" => Ok(Self::Project),
            "folder" => Ok(Self::Folder),
            "file" => Ok(Self::File),
            _ => Err((StatusCode::BAD_REQUEST, "Unknown item kind".to_string())),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Document => "document",
            Self::Project => "project",
            Self::Folder => "folder",
            Self::File => "file",
        }
    }
}

async fn can_open_file(state: &AppState, file_id: &str, user_id: &str) -> bool {
    let row = sqlx::query_as::<_, (String, Option<String>, Option<String>)>(sql(
        "SELECT owner_id, document_id, folder_id FROM files WHERE id = $1 AND deleted_at IS NULL",
    ))
    .bind(file_id)
    .fetch_optional(&state.db)
    .await
    .ok()
    .flatten();
    let Some((owner_id, document_id, folder_id)) = row else {
        return false;
    };
    owner_id == user_id
        || crate::teams::content_role(state, &owner_id, user_id).await.is_some()
        || crate::drive::files::can_read_shared_file(state, file_id, &owner_id, &document_id, &folder_id, user_id).await
}

pub async fn can_open(state: &AppState, kind: ItemKind, item_id: &str, user_id: &str) -> bool {
    let share_kind = match kind {
        ItemKind::Document => ShareKind::Document,
        ItemKind::Project => ShareKind::Project,
        ItemKind::Folder => ShareKind::Folder,
        ItemKind::File => return can_open_file(state, item_id, user_id).await,
    };
    has_access(state, share_kind, item_id, user_id).await.unwrap_or(false)
}

pub async fn require_open(state: &AppState, kind: ItemKind, item_id: &str, user_id: &str) -> Result<(), ApiError> {
    if can_open(state, kind, item_id, user_id).await {
        Ok(())
    } else {
        Err((StatusCode::NOT_FOUND, "Item not found".to_string()))
    }
}

pub async fn forget_item(state: &AppState, kind: &str, item_id: &str) {
    for table in ["item_tags", "recent_items"] {
        let statement = format!("DELETE FROM {table} WHERE item_kind = $1 AND item_id = $2");
        let _ = sqlx::query(crate::db::sql_owned(statement)).bind(kind).bind(item_id).execute(&state.db).await;
    }
}
