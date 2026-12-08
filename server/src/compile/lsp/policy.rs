use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use axum::{extract::State, http::StatusCode, Json};
use axum_extra::extract::cookie::SignedCookieJar;
use serde::{Deserialize, Serialize};

use crate::admin::site_settings::{load_settings, save_settings};
use crate::admin::users::require_admin;
use crate::compile::compiler::env_usize;
use crate::AppState;

pub const TURNED_OFF_MESSAGE: &str = "Editor suggestions are turned off on this server.";

const ENABLED_KEY: &str = "lsp.enabled";
const MAX_SESSIONS_KEY: &str = "lsp.max_sessions";
const MAX_SESSIONS_PER_USER_KEY: &str = "lsp.max_sessions_per_user";
const HIGHEST_SESSION_LIMIT: usize = 1000;
const HIGHEST_PER_USER_LIMIT: usize = 50;

static ENABLED: AtomicBool = AtomicBool::new(true);
static MAX_SESSIONS: AtomicUsize = AtomicUsize::new(0);
static MAX_SESSIONS_PER_USER: AtomicUsize = AtomicUsize::new(0);

type ApiError = (StatusCode, String);

#[derive(Serialize)]
pub struct PublicLspPolicy {
    pub enabled: bool,
}

#[derive(Serialize, Deserialize)]
pub struct LspPolicy {
    pub enabled: bool,
    pub max_sessions: usize,
    pub max_sessions_per_user: usize,
}

fn default_max_sessions() -> usize {
    env_usize("LSP_MAX_SESSIONS", 64)
}

fn default_max_sessions_per_user() -> usize {
    env_usize("LSP_MAX_SESSIONS_PER_USER", 4)
}

pub fn is_enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

pub fn max_sessions() -> usize {
    match MAX_SESSIONS.load(Ordering::Relaxed) {
        0 => default_max_sessions(),
        limit => limit,
    }
}

pub fn max_sessions_per_user() -> usize {
    match MAX_SESSIONS_PER_USER.load(Ordering::Relaxed) {
        0 => default_max_sessions_per_user(),
        limit => limit,
    }
}

fn current_policy() -> LspPolicy {
    LspPolicy { enabled: is_enabled(), max_sessions: max_sessions(), max_sessions_per_user: max_sessions_per_user() }
}

pub async fn reload(state: &AppState) {
    let settings = load_settings(state, "lsp.").await;
    let number = |key: &str| settings.get(key).and_then(|value| value.parse::<usize>().ok()).unwrap_or(0);
    ENABLED.store(settings.get(ENABLED_KEY).map(|value| value == "true").unwrap_or(true), Ordering::Relaxed);
    MAX_SESSIONS.store(number(MAX_SESSIONS_KEY), Ordering::Relaxed);
    MAX_SESSIONS_PER_USER.store(number(MAX_SESSIONS_PER_USER_KEY), Ordering::Relaxed);
}

pub async fn own_policy() -> Json<PublicLspPolicy> {
    Json(PublicLspPolicy { enabled: is_enabled() })
}

pub async fn get_policy(State(state): State<AppState>, jar: SignedCookieJar) -> Result<Json<LspPolicy>, ApiError> {
    require_admin(&state, &jar).await?;
    reload(&state).await;
    Ok(Json(current_policy()))
}

pub async fn update_policy(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    client: crate::accounts::client_info::ClientInfo,
    Json(payload): Json<LspPolicy>,
) -> Result<Json<LspPolicy>, ApiError> {
    let admin_id = require_admin(&state, &jar).await?;
    if !(1..=HIGHEST_SESSION_LIMIT).contains(&payload.max_sessions) {
        return Err((StatusCode::BAD_REQUEST, format!("Sessions for the server must be between 1 and {HIGHEST_SESSION_LIMIT}")));
    }
    if !(1..=HIGHEST_PER_USER_LIMIT).contains(&payload.max_sessions_per_user) {
        return Err((StatusCode::BAD_REQUEST, format!("Sessions for each person must be between 1 and {HIGHEST_PER_USER_LIMIT}")));
    }

    save_settings(
        &state,
        &[
            (ENABLED_KEY, payload.enabled.to_string()),
            (MAX_SESSIONS_KEY, payload.max_sessions.to_string()),
            (MAX_SESSIONS_PER_USER_KEY, payload.max_sessions_per_user.to_string()),
        ],
    )
    .await
    .map_err(crate::http::server_errors::hidden)?;
    reload(&state).await;

    let summary = format!(
        "{}, {} sessions, {} for each person",
        if payload.enabled { "on" } else { "off" },
        payload.max_sessions,
        payload.max_sessions_per_user
    );
    crate::admin::audit::record(&state, &admin_id, &client, "settings.language_server", "", &summary).await;
    Ok(Json(current_policy()))
}
