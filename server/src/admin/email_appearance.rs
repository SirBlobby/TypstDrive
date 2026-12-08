use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use axum_extra::extract::cookie::SignedCookieJar;
use serde::{Deserialize, Serialize};

use crate::accounts::client_info::ClientInfo;
use crate::admin::{audit, users::require_admin};
use crate::email::appearance::{self, EmailAppearance};
use crate::email::samples::{sample, SampleMessage};
use crate::AppState;

type ApiError = (StatusCode, String);

#[derive(Deserialize)]
pub struct PreviewRequest {
    #[serde(flatten)]
    pub appearance: EmailAppearance,
    pub message: SampleMessage,
}

#[derive(Serialize)]
pub struct EmailPreview {
    pub subject: String,
    pub html: String,
}

async fn check_theme(state: &AppState, theme: &str) -> Result<(), ApiError> {
    match appearance::palettes_for(state, theme).await {
        Some(_) => Ok(()),
        None => Err((StatusCode::BAD_REQUEST, "That theme does not exist any more. Choose another one.".to_string())),
    }
}

pub async fn get_appearance(State(state): State<AppState>, jar: SignedCookieJar) -> Result<Json<EmailAppearance>, ApiError> {
    require_admin(&state, &jar).await?;
    Ok(Json(appearance::load(&state).await))
}

pub async fn update_appearance(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    client: ClientInfo,
    Json(payload): Json<EmailAppearance>,
) -> Result<Json<EmailAppearance>, ApiError> {
    let admin_id = require_admin(&state, &jar).await?;
    check_theme(&state, &payload.theme).await?;
    appearance::save(&state, &payload).await.map_err(crate::http::server_errors::hidden)?;

    let details = format!("theme {}, mode {}", payload.theme, payload.mode.as_str());
    audit::record(&state, &admin_id, &client, "settings.email", "", &details).await;
    Ok(Json(payload))
}

pub async fn preview(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    Json(payload): Json<PreviewRequest>,
) -> Result<Json<EmailPreview>, ApiError> {
    require_admin(&state, &jar).await?;
    check_theme(&state, &payload.appearance.theme).await?;
    let brand = crate::email::brand::load_with(&state, &payload.appearance).await;
    let message = sample(&brand, payload.message);
    Ok(Json(EmailPreview { subject: message.subject, html: message.html }))
}
