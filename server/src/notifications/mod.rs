pub mod comments;
mod delivery;
pub mod handlers;
pub mod mentions;
pub mod settings;

use uuid::Uuid;

use crate::db::sql;
use crate::AppState;

pub use delivery::spawn_digests;
pub use settings::EmailTiming;

const MAX_PREVIEW_CHARACTERS: usize = 200;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NotificationKind {
    Mention,
    Assigned,
    Reply,
    Comment,
    Shared,
}

impl NotificationKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mention => "mention",
            Self::Assigned => "assigned",
            Self::Reply => "reply",
            Self::Comment => "comment",
            Self::Shared => "shared",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "mention" => Some(Self::Mention),
            "assigned" => Some(Self::Assigned),
            "reply" => Some(Self::Reply),
            "comment" => Some(Self::Comment),
            "shared" => Some(Self::Shared),
            _ => None,
        }
    }
}

pub struct NewNotification {
    pub recipient_id: String,
    pub kind: NotificationKind,
    pub item_kind: &'static str,
    pub item_id: String,
    pub file_id: Option<String>,
    pub comment_id: Option<String>,
    pub actor_id: String,
    pub preview: Option<String>,
}

fn shortened(text: &str) -> String {
    let plain = mentions::plain_text(text);
    let mut preview: String = plain.chars().take(MAX_PREVIEW_CHARACTERS).collect();
    if plain.chars().count() > MAX_PREVIEW_CHARACTERS {
        preview.push('…');
    }
    preview
}

pub async fn is_muted(state: &AppState, user_id: &str, item_kind: &str, item_id: &str) -> bool {
    sqlx::query_as::<_, (String,)>(sql("SELECT user_id FROM muted_items WHERE user_id = $1 AND item_kind = $2 AND item_id = $3"))
        .bind(user_id)
        .bind(item_kind)
        .bind(item_id)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten()
        .is_some()
}

pub async fn notify(state: &AppState, notification: NewNotification) -> Option<(String, EmailTiming)> {
    if notification.recipient_id == notification.actor_id || is_muted(state, &notification.recipient_id, notification.item_kind, &notification.item_id).await {
        return None;
    }
    let id = Uuid::new_v4().to_string();
    let inserted = sqlx::query(sql(
        "INSERT INTO notifications (id, user_id, kind, item_kind, item_id, file_id, comment_id, actor_id, preview, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    ))
    .bind(&id)
    .bind(&notification.recipient_id)
    .bind(notification.kind.as_str())
    .bind(notification.item_kind)
    .bind(&notification.item_id)
    .bind(&notification.file_id)
    .bind(&notification.comment_id)
    .bind(&notification.actor_id)
    .bind(notification.preview.as_deref().map(shortened))
    .bind(chrono::Utc::now().format("%Y-%m-%d %H:%M:%S%.3f").to_string())
    .execute(&state.db)
    .await;
    if let Err(error) = inserted {
        tracing::warn!("Could not save a notification: {error}");
        return None;
    }
    let timing = settings::load(state, &notification.recipient_id).await.timing(notification.kind);
    if timing == EmailTiming::Instant && notification.kind != NotificationKind::Shared {
        delivery::send_instant(state, &id).await;
    }
    Some((id, timing))
}

pub async fn mark_emailed(state: &AppState, notification_id: &str) {
    let _ = sqlx::query(sql("UPDATE notifications SET emailed_at = $1 WHERE id = $2"))
        .bind(crate::db::timestamp_now())
        .bind(notification_id)
        .execute(&state.db)
        .await;
}
