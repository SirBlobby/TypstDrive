use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;
use axum::Json;
use serde::Serialize;

use super::{database_error, not_found};
use crate::accounts::storage::{quota_for, usage_for, StorageUsage};
use crate::api::authentication::{authenticate, effective_rate_limit, scopes_from_text, ApiCaller, ApiScope};
use crate::api::limits::{effective_limits, key_count, requests_today};
use crate::db::sql;
use crate::teams::handlers::user_teams;
use crate::AppState;

#[derive(Serialize)]
pub struct ActiveSpace {
    pub kind: &'static str,
    pub id: String,
    pub name: String,
    pub role: String,
}

#[derive(Serialize)]
pub struct KeySummary {
    pub name: String,
    pub prefix: String,
    pub scopes: Vec<&'static str>,
    pub expires_at: Option<String>,
}

#[derive(Serialize)]
pub struct AccountView {
    pub id: String,
    pub username: String,
    pub space: ActiveSpace,
    pub key: KeySummary,
}

#[derive(Serialize)]
pub struct StorageView {
    pub space_id: String,
    #[serde(flatten)]
    pub usage: StorageUsage,
    pub quota_bytes: i64,
}

#[derive(Serialize)]
pub struct UsageView {
    pub requests_today: i64,
    pub daily_quota: i64,
    pub rate_limit_per_minute: i64,
    pub key_count: i64,
    pub max_keys: i64,
}

struct KeyRow {
    name: String,
    prefix: String,
    scopes: String,
    expires_at: Option<String>,
    rate_limit: i64,
}

async fn caller_key(state: &AppState, caller: &ApiCaller) -> Result<KeyRow, Response> {
    let (name, prefix, scopes, expires_at, rate_limit) = sqlx::query_as::<_, (String, String, String, Option<String>, i64)>(sql(
        "SELECT name, key_prefix, scopes, expires_at, rate_limit FROM api_keys WHERE id = $1 AND user_id = $2",
    ))
    .bind(&caller.key_id)
    .bind(&caller.user_id)
    .fetch_optional(&state.db)
    .await
    .map_err(database_error)?
    .ok_or_else(|| not_found("API key"))?;
    Ok(KeyRow { name, prefix, scopes, expires_at, rate_limit })
}

async fn active_space(state: &AppState, caller: &ApiCaller, username: &str) -> Result<ActiveSpace, Response> {
    if caller.account_id == caller.user_id {
        return Ok(ActiveSpace { kind: "personal", id: caller.user_id.clone(), name: username.to_string(), role: "owner".to_string() });
    }
    let team = user_teams(state, &caller.user_id)
        .await
        .map_err(database_error)?
        .into_iter()
        .find(|team| team.id == caller.account_id)
        .ok_or_else(|| not_found("Team"))?;
    Ok(ActiveSpace { kind: "team", id: team.id, name: team.name, role: team.role })
}

pub async fn get_account(State(state): State<AppState>, headers: HeaderMap) -> Result<Json<AccountView>, Response> {
    let caller = authenticate(&state, &headers, ApiScope::Read).await?;
    let (username,) = sqlx::query_as::<_, (String,)>(sql("SELECT username FROM users WHERE id = $1"))
        .bind(&caller.user_id)
        .fetch_optional(&state.db)
        .await
        .map_err(database_error)?
        .ok_or_else(|| not_found("Account"))?;

    let key = caller_key(&state, &caller).await?;
    let space = active_space(&state, &caller, &username).await?;
    let scopes = scopes_from_text(&key.scopes).into_iter().map(ApiScope::as_str).collect();
    Ok(Json(AccountView {
        id: caller.user_id,
        username,
        space,
        key: KeySummary { name: key.name, prefix: key.prefix, scopes, expires_at: key.expires_at },
    }))
}

pub async fn get_storage(State(state): State<AppState>, headers: HeaderMap) -> Result<Json<StorageView>, Response> {
    let caller = authenticate(&state, &headers, ApiScope::Read).await?;
    let usage = usage_for(&state, &caller.account_id).await;
    let quota_bytes = quota_for(&state, &caller.account_id).await;
    Ok(Json(StorageView { space_id: caller.account_id, usage, quota_bytes }))
}

pub async fn get_usage(State(state): State<AppState>, headers: HeaderMap) -> Result<Json<UsageView>, Response> {
    let caller = authenticate(&state, &headers, ApiScope::Read).await?;
    let key = caller_key(&state, &caller).await?;
    let limits = effective_limits(&state, &caller.user_id).await;
    let pending = crate::api::usage_buffer::pending_today(&caller.user_id);
    Ok(Json(UsageView {
        requests_today: requests_today(&state, &caller.user_id).await + pending,
        daily_quota: limits.daily_quota,
        rate_limit_per_minute: effective_rate_limit(key.rate_limit, limits.rate_limit),
        key_count: key_count(&state, &caller.user_id).await,
        max_keys: limits.max_keys,
    }))
}
