use axum::{extract::State, http::StatusCode, Json};
use axum_extra::extract::cookie::SignedCookieJar;
use serde::{Deserialize, Serialize};

use crate::admin::site_settings::{load_settings, save_settings};
use crate::admin::users::require_admin;
use crate::AppState;

const MAX_VERSIONS_KEY: &str = "storage.max_versions_per_project";
const AUTOMATIC_VERSIONS_KEY: &str = "storage.project_automatic_versions";
const MAX_FILE_MB_KEY: &str = "storage.project_version_max_file_mb";
const HIGHEST_VERSION_LIMIT: i64 = 100_000;
const HIGHEST_FILE_MB: i64 = 10_000;
const BYTES_PER_MB: i64 = 1024 * 1024;

type ApiError = (StatusCode, String);

#[derive(Serialize, Deserialize, Clone, Copy)]
pub struct ProjectVersionSettings {
    pub max_versions: i64,
    pub automatic_versions: bool,
    pub max_file_mb: i64,
}

#[derive(Serialize)]
pub struct ProjectVersionSettingsResponse {
    #[serde(flatten)]
    pub settings: ProjectVersionSettings,
    pub removed_versions: u64,
}

impl ProjectVersionSettings {
    pub fn keeps_file(&self, size_bytes: usize) -> bool {
        self.max_file_mb <= 0 || (size_bytes as i64) <= self.max_file_mb * BYTES_PER_MB
    }
}

pub async fn load(state: &AppState) -> ProjectVersionSettings {
    let settings = load_settings(state, "storage.").await;
    let number = |key: &str| settings.get(key).and_then(|value| value.parse::<i64>().ok()).unwrap_or(0);
    ProjectVersionSettings {
        max_versions: number(MAX_VERSIONS_KEY),
        automatic_versions: settings.get(AUTOMATIC_VERSIONS_KEY).map(|value| value == "true").unwrap_or(true),
        max_file_mb: number(MAX_FILE_MB_KEY),
    }
}

pub async fn get_settings(State(state): State<AppState>, jar: SignedCookieJar) -> Result<Json<ProjectVersionSettingsResponse>, ApiError> {
    require_admin(&state, &jar).await?;
    Ok(Json(ProjectVersionSettingsResponse { settings: load(&state).await, removed_versions: 0 }))
}

pub async fn update_settings(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    client: crate::accounts::client_info::ClientInfo,
    Json(payload): Json<ProjectVersionSettings>,
) -> Result<Json<ProjectVersionSettingsResponse>, ApiError> {
    let admin_id = require_admin(&state, &jar).await?;
    if !(0..=HIGHEST_VERSION_LIMIT).contains(&payload.max_versions) {
        return Err((StatusCode::BAD_REQUEST, format!("The version limit must be between 0 and {HIGHEST_VERSION_LIMIT}")));
    }
    if !(0..=HIGHEST_FILE_MB).contains(&payload.max_file_mb) {
        return Err((StatusCode::BAD_REQUEST, format!("The file size limit must be between 0 and {HIGHEST_FILE_MB} MB")));
    }

    save_settings(
        &state,
        &[
            (MAX_VERSIONS_KEY, payload.max_versions.to_string()),
            (AUTOMATIC_VERSIONS_KEY, payload.automatic_versions.to_string()),
            (MAX_FILE_MB_KEY, payload.max_file_mb.to_string()),
        ],
    )
    .await
    .map_err(crate::http::server_errors::hidden)?;

    let summary = format!(
        "keep {}, automatic {}, largest file {} MB",
        payload.max_versions,
        if payload.automatic_versions { "on" } else { "off" },
        payload.max_file_mb
    );
    crate::admin::audit::record(&state, &admin_id, &client, "settings.project_versions", "", &summary).await;

    let removed_versions = super::retention::prune_all_projects(&state, payload.max_versions)
        .await
        .map_err(crate::http::server_errors::hidden)?;
    Ok(Json(ProjectVersionSettingsResponse { settings: payload, removed_versions }))
}
