use axum::{extract::State, http::StatusCode, Json};
use axum_extra::extract::cookie::SignedCookieJar;
use serde::{Deserialize, Serialize};

use super::ApiError;
use crate::admin::site_settings::{load_settings, save_settings};
use crate::admin::users::require_admin;
use crate::AppState;

const ENABLED_KEY: &str = "zip_import.enabled";
const MAX_FILES_KEY: &str = "zip_import.max_files";
const MAX_FILE_MB_KEY: &str = "zip_import.max_file_mb";
const MAX_TOTAL_MB_KEY: &str = "zip_import.max_total_mb";
const HIGHEST_FILES: u64 = 10_000;
const HIGHEST_MB: u64 = 2000;

#[derive(Clone, Serialize, Deserialize)]
pub struct ZipImportPolicy {
    pub enabled: bool,
    pub max_files: u64,
    pub max_file_mb: u64,
    pub max_total_mb: u64,
}

impl Default for ZipImportPolicy {
    fn default() -> Self {
        Self { enabled: true, max_files: 1000, max_file_mb: 50, max_total_mb: 200 }
    }
}

#[derive(Serialize)]
pub struct PublicZipImportPolicy {
    pub enabled: bool,
}

pub async fn load_policy(state: &AppState) -> ZipImportPolicy {
    let settings = load_settings(state, "zip_import.").await;
    let defaults = ZipImportPolicy::default();
    let number = |key: &str, default: u64| settings.get(key).and_then(|value| value.parse().ok()).unwrap_or(default);
    ZipImportPolicy {
        enabled: settings.get(ENABLED_KEY).map(|value| value == "true").unwrap_or(defaults.enabled),
        max_files: number(MAX_FILES_KEY, defaults.max_files),
        max_file_mb: number(MAX_FILE_MB_KEY, defaults.max_file_mb),
        max_total_mb: number(MAX_TOTAL_MB_KEY, defaults.max_total_mb),
    }
}

pub async fn own_policy(State(state): State<AppState>) -> Json<PublicZipImportPolicy> {
    Json(PublicZipImportPolicy { enabled: load_policy(&state).await.enabled })
}

pub async fn get_policy(State(state): State<AppState>, jar: SignedCookieJar) -> Result<Json<ZipImportPolicy>, ApiError> {
    require_admin(&state, &jar).await?;
    Ok(Json(load_policy(&state).await))
}

fn check_range(label: &str, value: u64, highest: u64) -> Result<(), ApiError> {
    if (1..=highest).contains(&value) {
        return Ok(());
    }
    Err((StatusCode::BAD_REQUEST, format!("{label} must be between 1 and {highest}")))
}

pub async fn update_policy(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    client: crate::accounts::client_info::ClientInfo,
    Json(payload): Json<ZipImportPolicy>,
) -> Result<Json<ZipImportPolicy>, ApiError> {
    let admin_id = require_admin(&state, &jar).await?;
    check_range("Files in an archive", payload.max_files, HIGHEST_FILES)?;
    check_range("Largest file in MB", payload.max_file_mb, HIGHEST_MB)?;
    check_range("Unpacked size in MB", payload.max_total_mb, HIGHEST_MB)?;

    save_settings(
        &state,
        &[
            (ENABLED_KEY, payload.enabled.to_string()),
            (MAX_FILES_KEY, payload.max_files.to_string()),
            (MAX_FILE_MB_KEY, payload.max_file_mb.to_string()),
            (MAX_TOTAL_MB_KEY, payload.max_total_mb.to_string()),
        ],
    )
    .await
    .map_err(crate::http::server_errors::hidden)?;

    let summary = format!(
        "{}, {} files, {} MB for each file, {} MB unpacked",
        if payload.enabled { "on" } else { "off" },
        payload.max_files,
        payload.max_file_mb,
        payload.max_total_mb
    );
    crate::admin::audit::record(&state, &admin_id, &client, "settings.zip_import", "", &summary).await;
    Ok(Json(payload))
}
