use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};

use super::delivery::{actor_name, item_name_and_path, summary, StoredNotification, SELECT_NOTIFICATIONS};
use crate::accounts::signed_in::SignedInUser;
use crate::db::{sql, sql_owned};
use crate::drive::people::load_people;
use crate::AppState;

type ApiError = (StatusCode, String);

const LISTED: i64 = 50;

#[derive(Serialize)]
pub struct NotificationView {
    id: String,
    kind: String,
    summary: String,
    preview: Option<String>,
    path: String,
    actor_avatar: Option<String>,
    created_at: String,
    read: bool,
}

#[derive(Serialize)]
pub struct NotificationList {
    items: Vec<NotificationView>,
    unread: i64,
}

#[derive(Deserialize)]
pub struct ReadRequest {
    ids: Option<Vec<String>>,
}

fn internal_error(error: impl ToString) -> ApiError {
    crate::http::server_errors::hidden(error)
}

async fn unread_count(state: &AppState, user_id: &str) -> Result<i64, ApiError> {
    sqlx::query_as::<_, (i64,)>(sql("SELECT CAST(COUNT(*) AS BIGINT) FROM notifications WHERE user_id = $1 AND read_at IS NULL"))
        .bind(user_id)
        .fetch_one(&state.db)
        .await
        .map(|(count,)| count)
        .map_err(internal_error)
}

pub async fn list_notifications(State(state): State<AppState>, SignedInUser(user_id): SignedInUser) -> Result<Json<NotificationList>, ApiError> {
    let rows = sqlx::query_as::<_, StoredNotification>(sql_owned(format!(
        "{SELECT_NOTIFICATIONS} WHERE user_id = $1 ORDER BY created_at DESC LIMIT {LISTED}"
    )))
    .bind(&user_id)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;
    let actor_ids: Vec<String> = rows.iter().filter_map(|row| row.actor_id.clone()).collect();
    let people = load_people(&state, &actor_ids).await;
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        let (item, path) = item_name_and_path(&state, &row).await;
        let actor = actor_name(&state, row.actor_id.as_deref()).await;
        items.push(NotificationView {
            summary: summary(&row.kind, &actor, &item),
            actor_avatar: row.actor_id.as_ref().and_then(|id| people.get(id)).and_then(|person| person.avatar_url.clone()),
            read: row.read_at.is_some(),
            id: row.id,
            kind: row.kind,
            preview: row.preview,
            path,
            created_at: row.created_at,
        });
    }
    Ok(Json(NotificationList { items, unread: unread_count(&state, &user_id).await? }))
}

pub async fn unread(State(state): State<AppState>, SignedInUser(user_id): SignedInUser) -> Result<Json<i64>, ApiError> {
    Ok(Json(unread_count(&state, &user_id).await?))
}

pub async fn mark_read(State(state): State<AppState>, SignedInUser(user_id): SignedInUser, Json(request): Json<ReadRequest>) -> Result<StatusCode, ApiError> {
    let now = crate::db::timestamp_now();
    match request.ids {
        Some(ids) => {
            for id in ids {
                sqlx::query(sql("UPDATE notifications SET read_at = $1 WHERE id = $2 AND user_id = $3 AND read_at IS NULL"))
                    .bind(&now)
                    .bind(&id)
                    .bind(&user_id)
                    .execute(&state.db)
                    .await
                    .map_err(internal_error)?;
            }
        }
        None => {
            sqlx::query(sql("UPDATE notifications SET read_at = $1 WHERE user_id = $2 AND read_at IS NULL"))
                .bind(&now)
                .bind(&user_id)
                .execute(&state.db)
                .await
                .map_err(internal_error)?;
        }
    }
    Ok(StatusCode::NO_CONTENT)
}
