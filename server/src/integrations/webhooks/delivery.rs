use std::time::Duration;

use hmac::{Hmac, KeyInit, Mac};
use serde_json::{json, Value};
use sqlx::FromRow;
use uuid::Uuid;

use super::WebhookEvent;
use crate::db::sql;
use crate::AppState;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const RETRY_DELAYS: [Duration; 2] = [Duration::from_secs(30), Duration::from_secs(120)];
const KEPT_DELIVERIES: i64 = 25;

#[derive(FromRow, Clone)]
pub struct StoredHook {
    pub id: String,
    pub url: String,
    pub secret: String,
    pub events: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HookStyle {
    Discord,
    Slack,
    Plain,
}

pub fn style_of(url: &str) -> HookStyle {
    let lower = url.to_lowercase();
    if lower.starts_with("https://discord.com/api/webhooks/") || lower.starts_with("https://discordapp.com/api/webhooks/") {
        HookStyle::Discord
    } else if lower.starts_with("https://hooks.slack.com/") {
        HookStyle::Slack
    } else {
        HookStyle::Plain
    }
}

pub async fn hooks_for(state: &AppState, account_id: &str, event: &str) -> Vec<StoredHook> {
    sqlx::query_as::<_, StoredHook>(sql("SELECT id, url, secret, events FROM webhooks WHERE account_id = $1 AND disabled = 0"))
        .bind(account_id)
        .fetch_all(&state.db)
        .await
        .unwrap_or_default()
        .into_iter()
        .filter(|hook| hook.events.split(',').any(|wanted| wanted == event))
        .collect()
}

fn chat_text(payload: &WebhookEvent) -> String {
    let mut text = payload.summary.clone();
    if let Some(quote) = payload.text.as_deref().filter(|quote| !quote.is_empty()) {
        text.push_str(&format!("\n> {}", quote.replace('\n', "\n> ")));
    }
    if let Some(url) = &payload.url {
        text.push_str(&format!("\n{url}"));
    }
    text
}

fn body_for(style: HookStyle, payload: &WebhookEvent) -> Value {
    match style {
        HookStyle::Discord => json!({ "content": chat_text(payload), "allowed_mentions": { "parse": [] } }),
        HookStyle::Slack => json!({ "text": chat_text(payload) }),
        HookStyle::Plain => serde_json::to_value(payload).unwrap_or(Value::Null),
    }
}

pub fn signature(secret: &str, body: &str) -> String {
    let mut mac = Hmac::<sha2::Sha256>::new_from_slice(secret.as_bytes()).expect("any key length works");
    mac.update(body.as_bytes());
    format!("sha256={}", data_encoding::HEXLOWER.encode(&mac.finalize().into_bytes()))
}

fn post(url: &str, event: &str, body: &str, signature: &str) -> Result<u16, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout(REQUEST_TIMEOUT)
        .redirects(0)
        .user_agent("Typserif-Webhooks")
        .resolver(crate::security::remote_hosts::resolve_remote_host)
        .build();
    match agent
        .post(url)
        .set("Content-Type", "application/json")
        .set("X-Typserif-Event", event)
        .set("X-Typserif-Signature", signature)
        .send_string(body)
    {
        Ok(response) => Ok(response.status()),
        Err(ureq::Error::Status(code, _)) => Ok(code),
        Err(error) => Err(error.to_string()),
    }
}

async fn send_once(url: String, event: &'static str, body: String, signed: String) -> Result<u16, String> {
    tokio::task::spawn_blocking(move || post(&url, event, &body, &signed)).await.map_err(|error| error.to_string())?
}

pub async fn deliver(state: &AppState, hook: StoredHook, payload: WebhookEvent) {
    let body = body_for(style_of(&hook.url), &payload).to_string();
    let signed = signature(&hook.secret, &body);
    let mut attempts = 0;
    let mut outcome = send_once(hook.url.clone(), payload.event, body.clone(), signed.clone()).await;
    attempts += 1;
    for delay in RETRY_DELAYS {
        let should_retry = match &outcome {
            Ok(code) => *code >= 500 || *code == 429,
            Err(_) => true,
        };
        if !should_retry {
            break;
        }
        tokio::time::sleep(delay).await;
        outcome = send_once(hook.url.clone(), payload.event, body.clone(), signed.clone()).await;
        attempts += 1;
    }
    record(state, &hook.id, payload.event, &outcome, attempts).await;
}

pub async fn record(state: &AppState, hook_id: &str, event: &str, outcome: &Result<u16, String>, attempts: i64) {
    let (status, error) = match outcome {
        Ok(code) => (Some(i64::from(*code)), None),
        Err(error) => (None, Some(error.chars().take(300).collect::<String>())),
    };
    let _ = sqlx::query(sql(
        "INSERT INTO webhook_deliveries (id, webhook_id, event, status_code, error, attempts, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7)",
    ))
    .bind(Uuid::new_v4().to_string())
    .bind(hook_id)
    .bind(event)
    .bind(status)
    .bind(error)
    .bind(attempts)
    .bind(chrono::Utc::now().format("%Y-%m-%d %H:%M:%S%.3f").to_string())
    .execute(&state.db)
    .await;
    let stale = sqlx::query_as::<_, (String,)>(sql(
        "SELECT id FROM webhook_deliveries WHERE webhook_id = $1 ORDER BY created_at DESC LIMIT 1000 OFFSET $2",
    ))
    .bind(hook_id)
    .bind(KEPT_DELIVERIES)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();
    for (id,) in stale {
        let _ = sqlx::query(sql("DELETE FROM webhook_deliveries WHERE id = $1")).bind(&id).execute(&state.db).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_chat_services_and_signs() {
        assert!(style_of("https://discord.com/api/webhooks/1/abc") == HookStyle::Discord);
        assert!(style_of("https://hooks.slack.com/services/T/B/x") == HookStyle::Slack);
        assert!(style_of("https://example.com/hook") == HookStyle::Plain);
        assert_eq!(signature("key", "The quick brown fox jumps over the lazy dog"), "sha256=f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8");
    }
}
