use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use super::delivery::{self, StoredHook};
use super::{WebhookEvent, EVENTS};
use crate::accounts::signed_in::SignedInUser;
use crate::db::sql;
use crate::teams::membership;
use crate::AppState;

type ApiError = (StatusCode, String);

const MAX_PER_ACCOUNT: i64 = 20;
const MAX_NAME_LENGTH: usize = 60;
const MAX_URL_LENGTH: usize = 2000;
const SECRET_LENGTH: usize = 32;

#[derive(FromRow)]
struct HookRow {
    id: String,
    account_id: String,
    name: String,
    url: String,
    secret: String,
    events: String,
    disabled: i64,
}

#[derive(Serialize)]
pub struct WebhookView {
    id: String,
    account_id: String,
    owner_name: Option<String>,
    name: String,
    url: String,
    secret: String,
    events: Vec<String>,
    enabled: bool,
}

#[derive(Serialize, FromRow)]
pub struct DeliveryView {
    event: String,
    status_code: Option<i64>,
    error: Option<String>,
    attempts: i64,
    created_at: String,
}

#[derive(Deserialize)]
pub struct WebhookRequest {
    account_id: Option<String>,
    name: String,
    url: String,
    events: Vec<String>,
    enabled: Option<bool>,
}

fn internal_error(error: impl ToString) -> ApiError {
    crate::http::server_errors::hidden(error)
}

fn bad_request(message: impl Into<String>) -> ApiError {
    (StatusCode::BAD_REQUEST, message.into())
}

fn clean(request: &WebhookRequest) -> Result<(String, String, String), ApiError> {
    let name = request.name.trim().to_string();
    if name.is_empty() || name.chars().count() > MAX_NAME_LENGTH {
        return Err(bad_request(format!("Names are 1 to {MAX_NAME_LENGTH} characters")));
    }
    let url = request.url.trim().to_string();
    let is_web_address = url.starts_with("https://") || url.starts_with("http://");
    if !is_web_address || url.len() > MAX_URL_LENGTH || url.contains(char::is_whitespace) {
        return Err(bad_request("Enter a web address that starts with https://"));
    }
    let mut events: Vec<&str> = request.events.iter().map(String::as_str).filter(|event| EVENTS.contains(event)).collect();
    events.sort();
    events.dedup();
    if events.is_empty() {
        return Err(bad_request("Pick at least one event"));
    }
    Ok((name, url, events.join(",")))
}

async fn can_manage(state: &AppState, account_id: &str, user_id: &str) -> bool {
    account_id == user_id || membership(state, account_id, user_id).await.is_some_and(|role| role.can_change_content())
}

async fn owned_hook(state: &AppState, hook_id: &str, user_id: &str) -> Result<HookRow, ApiError> {
    let hook = sqlx::query_as::<_, HookRow>(sql("SELECT id, account_id, name, url, secret, events, disabled FROM webhooks WHERE id = $1"))
        .bind(hook_id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?
        .ok_or((StatusCode::NOT_FOUND, "Webhook not found".to_string()))?;
    if !can_manage(state, &hook.account_id, user_id).await {
        return Err((StatusCode::NOT_FOUND, "Webhook not found".to_string()));
    }
    Ok(hook)
}

fn to_view(hook: HookRow, owner_name: Option<String>) -> WebhookView {
    WebhookView {
        id: hook.id,
        account_id: hook.account_id,
        owner_name,
        name: hook.name,
        url: hook.url,
        secret: hook.secret,
        events: hook.events.split(',').map(str::to_string).collect(),
        enabled: hook.disabled == 0,
    }
}

pub async fn list_webhooks(State(state): State<AppState>, SignedInUser(user_id): SignedInUser) -> Result<Json<Vec<WebhookView>>, ApiError> {
    let teams = sqlx::query_as::<_, (String, String, String)>(sql(
        "SELECT teams.id, teams.name, team_members.role FROM teams INNER JOIN team_members ON team_members.team_id = teams.id WHERE team_members.user_id = $1",
    ))
    .bind(&user_id)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;
    let mut accounts = vec![(user_id.clone(), None)];
    accounts.extend(teams.into_iter().filter(|(_, _, role)| role != "viewer").map(|(id, name, _)| (id, Some(name))));

    let mut views = Vec::new();
    for (account_id, owner_name) in accounts {
        let hooks = sqlx::query_as::<_, HookRow>(sql(
            "SELECT id, account_id, name, url, secret, events, disabled FROM webhooks WHERE account_id = $1 ORDER BY created_at",
        ))
        .bind(&account_id)
        .fetch_all(&state.db)
        .await
        .map_err(internal_error)?;
        views.extend(hooks.into_iter().map(|hook| to_view(hook, owner_name.clone())));
    }
    Ok(Json(views))
}

pub async fn create_webhook(
    State(state): State<AppState>,
    SignedInUser(user_id): SignedInUser,
    Json(request): Json<WebhookRequest>,
) -> Result<StatusCode, ApiError> {
    let (name, url, events) = clean(&request)?;
    let account_id = request.account_id.clone().filter(|id| !id.is_empty()).unwrap_or_else(|| user_id.clone());
    if !can_manage(&state, &account_id, &user_id).await {
        return Err((StatusCode::FORBIDDEN, "You cannot add webhooks there".to_string()));
    }
    let (count,) = sqlx::query_as::<_, (i64,)>(sql("SELECT CAST(COUNT(*) AS BIGINT) FROM webhooks WHERE account_id = $1"))
        .bind(&account_id)
        .fetch_one(&state.db)
        .await
        .map_err(internal_error)?;
    if count >= MAX_PER_ACCOUNT {
        return Err(bad_request(format!("There can be up to {MAX_PER_ACCOUNT} webhooks")));
    }
    sqlx::query(sql(
        "INSERT INTO webhooks (id, account_id, name, url, secret, events, disabled, created_by, created_at) VALUES ($1, $2, $3, $4, $5, $6, 0, $7, $8)",
    ))
    .bind(Uuid::new_v4().to_string())
    .bind(&account_id)
    .bind(&name)
    .bind(&url)
    .bind(crate::accounts::random_text::random_text(SECRET_LENGTH))
    .bind(&events)
    .bind(&user_id)
    .bind(crate::db::timestamp_now())
    .execute(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(StatusCode::CREATED)
}

pub async fn update_webhook(
    State(state): State<AppState>,
    SignedInUser(user_id): SignedInUser,
    Path(hook_id): Path<String>,
    Json(request): Json<WebhookRequest>,
) -> Result<StatusCode, ApiError> {
    owned_hook(&state, &hook_id, &user_id).await?;
    let (name, url, events) = clean(&request)?;
    sqlx::query(sql("UPDATE webhooks SET name = $1, url = $2, events = $3, disabled = $4 WHERE id = $5"))
        .bind(&name)
        .bind(&url)
        .bind(&events)
        .bind(if request.enabled.unwrap_or(true) { 0i64 } else { 1i64 })
        .bind(&hook_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_webhook(State(state): State<AppState>, SignedInUser(user_id): SignedInUser, Path(hook_id): Path<String>) -> Result<StatusCode, ApiError> {
    owned_hook(&state, &hook_id, &user_id).await?;
    sqlx::query(sql("DELETE FROM webhook_deliveries WHERE webhook_id = $1"))
        .bind(&hook_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    sqlx::query(sql("DELETE FROM webhooks WHERE id = $1"))
        .bind(&hook_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn test_webhook(State(state): State<AppState>, SignedInUser(user_id): SignedInUser, Path(hook_id): Path<String>) -> Result<StatusCode, ApiError> {
    let hook = owned_hook(&state, &hook_id, &user_id).await?;
    let payload = WebhookEvent {
        event: "test",
        summary: format!("Test message for \"{}\" from Typserif", hook.name),
        item_kind: "none".to_string(),
        item_id: String::new(),
        item_name: String::new(),
        url: crate::http::site_url::link("/drive"),
        actor: String::new(),
        text: None,
        created_at: chrono::Utc::now().to_rfc3339(),
    };
    let stored = StoredHook { id: hook.id, url: hook.url, secret: hook.secret, events: hook.events };
    let state = state.clone();
    tokio::spawn(async move { delivery::deliver(&state, stored, payload).await });
    Ok(StatusCode::ACCEPTED)
}

pub async fn list_deliveries(
    State(state): State<AppState>,
    SignedInUser(user_id): SignedInUser,
    Path(hook_id): Path<String>,
) -> Result<Json<Vec<DeliveryView>>, ApiError> {
    owned_hook(&state, &hook_id, &user_id).await?;
    let deliveries = sqlx::query_as::<_, DeliveryView>(sql(
        "SELECT event, status_code, error, attempts, created_at FROM webhook_deliveries WHERE webhook_id = $1 ORDER BY created_at DESC",
    ))
    .bind(&hook_id)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(deliveries))
}
