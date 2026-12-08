use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use super::NotificationKind;
use crate::accounts::signed_in::SignedInUser;
use crate::db::sql;
use crate::drive::organize::item_kind::{require_open, ItemKind};
use crate::AppState;

type ApiError = (StatusCode, String);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EmailTiming {
    Instant,
    Daily,
    Off,
}

impl EmailTiming {
    fn parse(value: &str) -> Self {
        match value {
            "daily" => Self::Daily,
            "off" => Self::Off,
            _ => Self::Instant,
        }
    }
}

#[derive(Serialize, Deserialize, FromRow, Clone)]
pub struct NotificationSettings {
    pub email_mentions: String,
    pub email_assignments: String,
    pub email_replies: String,
    pub email_comments: String,
    pub email_shares: String,
}

impl Default for NotificationSettings {
    fn default() -> Self {
        Self {
            email_mentions: "instant".to_string(),
            email_assignments: "instant".to_string(),
            email_replies: "instant".to_string(),
            email_comments: "daily".to_string(),
            email_shares: "instant".to_string(),
        }
    }
}

impl NotificationSettings {
    pub fn timing(&self, kind: NotificationKind) -> EmailTiming {
        EmailTiming::parse(match kind {
            NotificationKind::Mention => &self.email_mentions,
            NotificationKind::Assigned => &self.email_assignments,
            NotificationKind::Reply => &self.email_replies,
            NotificationKind::Comment => &self.email_comments,
            NotificationKind::Shared => &self.email_shares,
        })
    }

    fn validate(&self) -> Result<(), ApiError> {
        let values = [&self.email_mentions, &self.email_assignments, &self.email_replies, &self.email_comments, &self.email_shares];
        if values.iter().all(|value| matches!(value.as_str(), "instant" | "daily" | "off")) {
            Ok(())
        } else {
            Err((StatusCode::BAD_REQUEST, "Each choice must be instant, daily or off".to_string()))
        }
    }
}

fn internal_error(error: impl ToString) -> ApiError {
    crate::http::server_errors::hidden(error)
}

pub async fn load(state: &AppState, user_id: &str) -> NotificationSettings {
    sqlx::query_as::<_, NotificationSettings>(sql(
        "SELECT email_mentions, email_assignments, email_replies, email_comments, email_shares FROM notification_settings WHERE user_id = $1",
    ))
    .bind(user_id)
    .fetch_optional(&state.db)
    .await
    .ok()
    .flatten()
    .unwrap_or_default()
}

pub async fn get_settings(State(state): State<AppState>, SignedInUser(user_id): SignedInUser) -> Json<NotificationSettings> {
    Json(load(&state, &user_id).await)
}

pub async fn update_settings(
    State(state): State<AppState>,
    SignedInUser(user_id): SignedInUser,
    Json(settings): Json<NotificationSettings>,
) -> Result<Json<NotificationSettings>, ApiError> {
    settings.validate()?;
    let last_digest = sqlx::query_as::<_, (Option<String>,)>(sql("SELECT last_digest_at FROM notification_settings WHERE user_id = $1"))
        .bind(&user_id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?
        .and_then(|(value,)| value);
    sqlx::query(sql("DELETE FROM notification_settings WHERE user_id = $1"))
        .bind(&user_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    sqlx::query(sql(
        "INSERT INTO notification_settings (user_id, email_mentions, email_assignments, email_replies, email_comments, email_shares, last_digest_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    ))
    .bind(&user_id)
    .bind(&settings.email_mentions)
    .bind(&settings.email_assignments)
    .bind(&settings.email_replies)
    .bind(&settings.email_comments)
    .bind(&settings.email_shares)
    .bind(last_digest)
    .execute(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(settings))
}

fn mutable_kind(kind: &str) -> Result<ItemKind, ApiError> {
    match ItemKind::parse(kind)? {
        kind @ (ItemKind::Document | ItemKind::Project) => Ok(kind),
        _ => Err((StatusCode::BAD_REQUEST, "Only documents and projects can be muted".to_string())),
    }
}

pub async fn get_muted(
    State(state): State<AppState>,
    SignedInUser(user_id): SignedInUser,
    Path((kind, item_id)): Path<(String, String)>,
) -> Result<Json<bool>, ApiError> {
    let kind = mutable_kind(&kind)?;
    Ok(Json(super::is_muted(&state, &user_id, kind.as_str(), &item_id).await))
}

pub async fn mute(
    State(state): State<AppState>,
    SignedInUser(user_id): SignedInUser,
    Path((kind, item_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    let kind = mutable_kind(&kind)?;
    require_open(&state, kind, &item_id, &user_id).await?;
    unmute_row(&state, &user_id, kind, &item_id).await?;
    sqlx::query(sql("INSERT INTO muted_items (user_id, item_kind, item_id) VALUES ($1, $2, $3)"))
        .bind(&user_id)
        .bind(kind.as_str())
        .bind(&item_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn unmute_row(state: &AppState, user_id: &str, kind: ItemKind, item_id: &str) -> Result<(), ApiError> {
    sqlx::query(sql("DELETE FROM muted_items WHERE user_id = $1 AND item_kind = $2 AND item_id = $3"))
        .bind(user_id)
        .bind(kind.as_str())
        .bind(item_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(())
}

pub async fn unmute(
    State(state): State<AppState>,
    SignedInUser(user_id): SignedInUser,
    Path((kind, item_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    let kind = mutable_kind(&kind)?;
    unmute_row(&state, &user_id, kind, &item_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
