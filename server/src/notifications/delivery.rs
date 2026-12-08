use std::time::Duration;

use sqlx::FromRow;

use super::settings::{self, EmailTiming};
use super::{mark_emailed, NotificationKind};
use crate::db::sql;
use crate::email::messages::{self, NotificationEmail};
use crate::AppState;

const DIGEST_CHECK_INTERVAL: Duration = Duration::from_secs(60 * 60);
const DIGEST_GAP_HOURS: i64 = 23;
const MAX_DIGEST_ENTRIES: usize = 30;

#[derive(FromRow, Clone)]
pub struct StoredNotification {
    pub id: String,
    pub user_id: String,
    pub kind: String,
    pub item_kind: String,
    pub item_id: String,
    pub file_id: Option<String>,
    pub comment_id: Option<String>,
    pub actor_id: Option<String>,
    pub preview: Option<String>,
    pub created_at: String,
    pub read_at: Option<String>,
}

pub const SELECT_NOTIFICATIONS: &str =
    "SELECT id, user_id, kind, item_kind, item_id, file_id, comment_id, actor_id, preview, created_at, read_at FROM notifications";

async fn name_of(state: &AppState, statement: &'static str, id: &str) -> Option<(String, Option<String>)> {
    sqlx::query_as::<_, (String, Option<String>)>(sql(statement)).bind(id).fetch_optional(&state.db).await.ok().flatten()
}

pub async fn item_name_and_path(state: &AppState, notification: &StoredNotification) -> (String, String) {
    if notification.item_kind == "project" {
        let name = name_of(state, "SELECT name, NULL FROM projects WHERE id = $1", &notification.item_id).await.map(|(name, _)| name);
        let mut path = format!("/project/{}", notification.item_id);
        if let Some(file_id) = &notification.file_id {
            path.push_str(&format!("?file={file_id}"));
            if let Some(comment_id) = &notification.comment_id {
                path.push_str(&format!("&comment={comment_id}"));
            }
        }
        return (name.unwrap_or_else(|| "a project".to_string()), path);
    }
    let found = name_of(state, "SELECT title, language FROM documents WHERE id = $1", &notification.item_id).await;
    let is_drawing = found.as_ref().is_some_and(|(_, language)| language.as_deref() == Some("drawing"));
    let base = if is_drawing { "/drawing" } else { "/doc" };
    let mut path = format!("{base}/{}", notification.item_id);
    if let Some(comment_id) = &notification.comment_id {
        path.push_str(&format!("?comment={comment_id}"));
    }
    (found.map(|(title, _)| title).unwrap_or_else(|| "a document".to_string()), path)
}

pub async fn actor_name(state: &AppState, actor_id: Option<&str>) -> String {
    let Some(actor_id) = actor_id else { return "Someone".to_string() };
    sqlx::query_as::<_, (String,)>(sql("SELECT username FROM users WHERE id = $1"))
        .bind(actor_id)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten()
        .map(|(name,)| name)
        .unwrap_or_else(|| "Someone".to_string())
}

pub fn summary(kind: &str, actor: &str, item: &str) -> String {
    match NotificationKind::parse(kind) {
        Some(NotificationKind::Mention) => format!("{actor} mentioned you in {item}"),
        Some(NotificationKind::Assigned) => format!("{actor} assigned you a comment in {item}"),
        Some(NotificationKind::Reply) => format!("{actor} replied in {item}"),
        Some(NotificationKind::Comment) => format!("{actor} commented on {item}"),
        Some(NotificationKind::Shared) => format!("{actor} shared {item} with you"),
        None => format!("Something changed in {item}"),
    }
}

async fn describe(state: &AppState, notification: &StoredNotification) -> NotificationEmail {
    let (item, path) = item_name_and_path(state, notification).await;
    let actor = actor_name(state, notification.actor_id.as_deref()).await;
    let line = summary(&notification.kind, &actor, &format!("\"{item}\""));
    NotificationEmail { subject: line.clone(), summary: line, preview: notification.preview.clone(), link: crate::http::site_url::link(&path) }
}

async fn recipient(state: &AppState, user_id: &str) -> Option<(String, String)> {
    let user = crate::accounts::lookup::user_by_id(state, user_id).await.ok().flatten()?;
    (!user.email.trim().is_empty()).then_some((user.username, user.email))
}

async fn load(state: &AppState, notification_id: &str) -> Option<StoredNotification> {
    sqlx::query_as::<_, StoredNotification>(crate::db::sql_owned(format!("{SELECT_NOTIFICATIONS} WHERE id = $1")))
        .bind(notification_id)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten()
}

pub async fn send_instant(state: &AppState, notification_id: &str) {
    if !state.mailer.is_configured() {
        return;
    }
    let (state, notification_id) = (state.clone(), notification_id.to_string());
    tokio::spawn(async move {
        let Some(notification) = load(&state, &notification_id).await else { return };
        let Some((username, email)) = recipient(&state, &notification.user_id).await else { return };
        let content = describe(&state, &notification).await;
        let message = messages::notification(&crate::email::brand::load(&state).await, &username, &content);
        match state.mailer.send(&email, message).await {
            Ok(()) => mark_emailed(&state, &notification.id).await,
            Err(error) => tracing::warn!("Notification email to {email} failed: {error}"),
        }
    });
}

async fn users_with_pending(state: &AppState) -> Vec<String> {
    sqlx::query_as::<_, (String,)>(sql("SELECT DISTINCT user_id FROM notifications WHERE emailed_at IS NULL AND read_at IS NULL"))
        .fetch_all(&state.db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|(user_id,)| user_id)
        .collect()
}

async fn digest_is_due(state: &AppState, user_id: &str) -> bool {
    let last = sqlx::query_as::<_, (Option<String>,)>(sql("SELECT last_digest_at FROM notification_settings WHERE user_id = $1"))
        .bind(user_id)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten()
        .and_then(|(value,)| value);
    let Some(last) = last.and_then(|value| chrono::NaiveDateTime::parse_from_str(&value, "%Y-%m-%d %H:%M:%S").ok()) else {
        return true;
    };
    chrono::Utc::now().naive_utc() - last >= chrono::Duration::hours(DIGEST_GAP_HOURS)
}

async fn record_digest(state: &AppState, user_id: &str) {
    let now = crate::db::timestamp_now();
    let updated = sqlx::query(sql("UPDATE notification_settings SET last_digest_at = $1 WHERE user_id = $2"))
        .bind(&now)
        .bind(user_id)
        .execute(&state.db)
        .await
        .map(|result| result.rows_affected())
        .unwrap_or(0);
    if updated == 0 {
        let _ = sqlx::query(sql("INSERT INTO notification_settings (user_id, last_digest_at) VALUES ($1, $2)"))
            .bind(user_id)
            .bind(&now)
            .execute(&state.db)
            .await;
    }
}

async fn send_digest(state: &AppState, user_id: &str) {
    if !digest_is_due(state, user_id).await {
        return;
    }
    let preferences = settings::load(state, user_id).await;
    let pending = sqlx::query_as::<_, StoredNotification>(crate::db::sql_owned(format!(
        "{SELECT_NOTIFICATIONS} WHERE user_id = $1 AND emailed_at IS NULL AND read_at IS NULL ORDER BY created_at DESC"
    )))
    .bind(user_id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();
    let daily: Vec<StoredNotification> = pending
        .into_iter()
        .filter(|notification| NotificationKind::parse(&notification.kind).is_some_and(|kind| preferences.timing(kind) == EmailTiming::Daily))
        .take(MAX_DIGEST_ENTRIES)
        .collect();
    if daily.is_empty() {
        return;
    }
    let Some((username, email)) = recipient(state, user_id).await else { return };
    let mut entries = Vec::with_capacity(daily.len());
    for notification in &daily {
        entries.push(describe(state, notification).await);
    }
    let link = crate::http::site_url::link("/drive");
    let message = messages::digest(&crate::email::brand::load(state).await, &username, &entries, link.as_deref());
    match state.mailer.send(&email, message).await {
        Ok(()) => {
            for notification in &daily {
                mark_emailed(state, &notification.id).await;
            }
            record_digest(state, user_id).await;
        }
        Err(error) => tracing::warn!("Daily summary to {email} failed: {error}"),
    }
}

pub fn spawn_digests(state: AppState) {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(DIGEST_CHECK_INTERVAL).await;
            if !state.mailer.is_configured() {
                continue;
            }
            for user_id in users_with_pending(&state).await {
                send_digest(&state, &user_id).await;
            }
        }
    });
}
