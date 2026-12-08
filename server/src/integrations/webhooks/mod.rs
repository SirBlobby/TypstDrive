mod delivery;
pub mod handlers;

use serde::Serialize;

use crate::db::sql;
use crate::AppState;

pub const EVENTS: [&str; 4] = ["comment", "mention", "share", "created"];

#[derive(Serialize, Clone)]
pub struct WebhookEvent {
    pub event: &'static str,
    pub summary: String,
    pub item_kind: String,
    pub item_id: String,
    pub item_name: String,
    pub url: Option<String>,
    pub actor: String,
    pub text: Option<String>,
    pub created_at: String,
}

pub struct EventDetails {
    pub item_kind: &'static str,
    pub item_id: String,
    pub actor_id: String,
    pub text: Option<String>,
}

async fn name_of(state: &AppState, statement: &'static str, id: &str) -> Option<String> {
    sqlx::query_as::<_, (String,)>(sql(statement)).bind(id).fetch_optional(&state.db).await.ok().flatten().map(|(name,)| name)
}

async fn describe(state: &AppState, event: &'static str, details: &EventDetails) -> WebhookEvent {
    let (item_name, path) = if details.item_kind == "project" {
        (name_of(state, "SELECT name FROM projects WHERE id = $1", &details.item_id).await, format!("/project/{}", details.item_id))
    } else {
        (name_of(state, "SELECT title FROM documents WHERE id = $1", &details.item_id).await, format!("/doc/{}", details.item_id))
    };
    let item_name = item_name.unwrap_or_else(|| "an item".to_string());
    let actor = name_of(state, "SELECT username FROM users WHERE id = $1", &details.actor_id).await.unwrap_or_else(|| "Someone".to_string());
    let summary = match event {
        "comment" => format!("{actor} commented on \"{item_name}\""),
        "mention" => format!("{actor} mentioned you in \"{item_name}\""),
        "share" => format!("{actor} shared \"{item_name}\""),
        _ => format!("{actor} created \"{item_name}\""),
    };
    WebhookEvent {
        event,
        summary,
        item_kind: details.item_kind.to_string(),
        item_id: details.item_id.clone(),
        item_name,
        url: crate::http::site_url::link(&path),
        actor,
        text: details.text.as_deref().map(crate::notifications::mentions::plain_text),
        created_at: chrono::Utc::now().to_rfc3339(),
    }
}

pub fn emit(state: &AppState, account_id: &str, event: &'static str, details: EventDetails) {
    let (state, account_id) = (state.clone(), account_id.to_string());
    tokio::spawn(async move {
        let hooks = delivery::hooks_for(&state, &account_id, event).await;
        if hooks.is_empty() {
            return;
        }
        let payload = describe(&state, event, &details).await;
        for hook in hooks {
            delivery::deliver(&state, hook, payload.clone()).await;
        }
    });
}
