use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};

use super::item_kind::{can_open, require_open, ItemKind};
use crate::accounts::signed_in::SignedInUser;
use crate::db::sql;
use crate::AppState;

type ApiError = (StatusCode, String);

const KEPT_PER_USER: i64 = 50;
const DEFAULT_LIMIT: usize = 6;
const MAX_LIMIT: usize = 24;

#[derive(Deserialize)]
pub struct RecentQuery {
    limit: Option<usize>,
}

#[derive(Serialize)]
pub struct RecentItem {
    pub kind: &'static str,
    pub id: String,
    pub name: String,
    pub language: Option<String>,
    pub opened_at: String,
}

fn internal_error(error: impl ToString) -> ApiError {
    crate::http::server_errors::hidden(error)
}

pub async fn record_opened(
    State(state): State<AppState>,
    SignedInUser(user_id): SignedInUser,
    Path((kind, item_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    let kind = ItemKind::parse(&kind)?;
    if !matches!(kind, ItemKind::Document | ItemKind::Project) {
        return Err((StatusCode::BAD_REQUEST, "Only documents and projects are remembered".to_string()));
    }
    require_open(&state, kind, &item_id, &user_id).await?;
    sqlx::query(sql("DELETE FROM recent_items WHERE user_id = $1 AND item_kind = $2 AND item_id = $3"))
        .bind(&user_id)
        .bind(kind.as_str())
        .bind(&item_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    sqlx::query(sql("INSERT INTO recent_items (user_id, item_kind, item_id, opened_at) VALUES ($1, $2, $3, $4)"))
        .bind(&user_id)
        .bind(kind.as_str())
        .bind(&item_id)
        .bind(crate::db::timestamp_now())
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    trim_history(&state, &user_id).await;
    Ok(StatusCode::NO_CONTENT)
}

async fn trim_history(state: &AppState, user_id: &str) {
    let stale = sqlx::query_as::<_, (String, String)>(sql(
        "SELECT item_kind, item_id FROM recent_items WHERE user_id = $1 ORDER BY opened_at DESC LIMIT 1000 OFFSET $2",
    ))
    .bind(user_id)
    .bind(KEPT_PER_USER)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();
    for (kind, item_id) in stale {
        let _ = sqlx::query(sql("DELETE FROM recent_items WHERE user_id = $1 AND item_kind = $2 AND item_id = $3"))
            .bind(user_id)
            .bind(&kind)
            .bind(&item_id)
            .execute(&state.db)
            .await;
    }
}

async fn describe(state: &AppState, kind: ItemKind, item_id: &str) -> Option<(String, Option<String>)> {
    let statement = match kind {
        ItemKind::Document => "SELECT title, language FROM documents WHERE id = $1 AND deleted_at IS NULL",
        ItemKind::Project => "SELECT name, NULL FROM projects WHERE id = $1 AND deleted_at IS NULL",
        _ => return None,
    };
    sqlx::query_as::<_, (String, Option<String>)>(sql(statement))
        .bind(item_id)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten()
}

pub async fn list_recent(
    State(state): State<AppState>,
    SignedInUser(user_id): SignedInUser,
    Query(query): Query<RecentQuery>,
) -> Result<Json<Vec<RecentItem>>, ApiError> {
    let limit = query.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let rows = sqlx::query_as::<_, (String, String, String)>(sql(
        "SELECT item_kind, item_id, opened_at FROM recent_items WHERE user_id = $1 ORDER BY opened_at DESC",
    ))
    .bind(&user_id)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;

    let mut items = Vec::new();
    for (kind, item_id, opened_at) in rows {
        if items.len() >= limit {
            break;
        }
        let Ok(kind) = ItemKind::parse(&kind) else { continue };
        if !can_open(&state, kind, &item_id, &user_id).await {
            continue;
        }
        if let Some((name, language)) = describe(&state, kind, &item_id).await {
            items.push(RecentItem { kind: kind.as_str(), id: item_id, name, language, opened_at });
        }
    }
    Ok(Json(items))
}

pub async fn clear_recent(State(state): State<AppState>, SignedInUser(user_id): SignedInUser) -> Result<StatusCode, ApiError> {
    sqlx::query(sql("DELETE FROM recent_items WHERE user_id = $1"))
        .bind(&user_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}
