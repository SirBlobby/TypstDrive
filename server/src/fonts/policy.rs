use axum::{extract::State, http::StatusCode, Json};
use axum_extra::extract::cookie::SignedCookieJar;
use serde::{Deserialize, Serialize};

use super::ApiError;
use crate::admin::site_settings::{load_settings, save_settings};
use crate::admin::users::require_admin;
use crate::AppState;

const GOOGLE_ENABLED_KEY: &str = "fonts.google_enabled";

#[derive(Clone, Serialize, Deserialize)]
pub struct FontPolicy {
    pub google_enabled: bool,
}

pub async fn load_policy(state: &AppState) -> FontPolicy {
    let settings = load_settings(state, "fonts.").await;
    FontPolicy { google_enabled: settings.get(GOOGLE_ENABLED_KEY).map(|value| value == "true").unwrap_or(true) }
}

pub async fn require_google(state: &AppState) -> Result<(), ApiError> {
    if load_policy(state).await.google_enabled {
        Ok(())
    } else {
        Err((StatusCode::FORBIDDEN, "Google Fonts import is turned off on this server".to_string()))
    }
}

pub async fn own_policy(State(state): State<AppState>) -> Json<FontPolicy> {
    Json(load_policy(&state).await)
}

pub async fn get_policy(State(state): State<AppState>, jar: SignedCookieJar) -> Result<Json<FontPolicy>, ApiError> {
    require_admin(&state, &jar).await?;
    Ok(Json(load_policy(&state).await))
}

pub async fn update_policy(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    client: crate::accounts::client_info::ClientInfo,
    Json(payload): Json<FontPolicy>,
) -> Result<Json<FontPolicy>, ApiError> {
    let admin_id = require_admin(&state, &jar).await?;
    save_settings(&state, &[(GOOGLE_ENABLED_KEY, payload.google_enabled.to_string())])
        .await
        .map_err(crate::http::server_errors::hidden)?;
    let summary = format!("Google Fonts import {}", if payload.google_enabled { "on" } else { "off" });
    crate::admin::audit::record(&state, &admin_id, &client, "settings.fonts", "", &summary).await;
    Ok(Json(payload))
}
