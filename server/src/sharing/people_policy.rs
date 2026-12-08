use axum::{extract::State, http::StatusCode, Json};
use axum_extra::extract::cookie::SignedCookieJar;
use serde::{Deserialize, Serialize};

use crate::admin::site_settings::{load_settings, save_settings};
use crate::admin::users::require_admin;
use crate::AppState;

type ApiError = (StatusCode, String);

const SUGGESTIONS_ENABLED_KEY: &str = "people.suggestions_enabled";

#[derive(Clone, Serialize, Deserialize)]
pub struct PeoplePolicy {
    pub suggestions_enabled: bool,
}

pub async fn load_policy(state: &AppState) -> PeoplePolicy {
    let settings = load_settings(state, "people.").await;
    PeoplePolicy { suggestions_enabled: settings.get(SUGGESTIONS_ENABLED_KEY).map(|value| value == "true").unwrap_or(true) }
}

pub async fn get_policy(State(state): State<AppState>, jar: SignedCookieJar) -> Result<Json<PeoplePolicy>, ApiError> {
    require_admin(&state, &jar).await?;
    Ok(Json(load_policy(&state).await))
}

pub async fn update_policy(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    client: crate::accounts::client_info::ClientInfo,
    Json(payload): Json<PeoplePolicy>,
) -> Result<Json<PeoplePolicy>, ApiError> {
    let admin_id = require_admin(&state, &jar).await?;
    save_settings(&state, &[(SUGGESTIONS_ENABLED_KEY, payload.suggestions_enabled.to_string())])
        .await
        .map_err(crate::http::server_errors::hidden)?;
    let summary = format!("people suggestions {}", if payload.suggestions_enabled { "on" } else { "off" });
    crate::admin::audit::record(&state, &admin_id, &client, "settings.people", "", &summary).await;
    Ok(Json(payload))
}
