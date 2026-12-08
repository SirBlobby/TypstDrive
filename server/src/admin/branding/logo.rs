use axum::extract::{Multipart, Query, State};
use axum::http::{header, StatusCode};
use axum::response::IntoResponse;
use axum::Json;
use axum_extra::extract::cookie::SignedCookieJar;
use serde::Deserialize;

use super::{current_branding, ApiError, Branding};
use crate::accounts::avatars::compress_image;
use crate::accounts::client_info::ClientInfo;
use crate::admin::users::require_admin;
use crate::db::sql;
use crate::AppState;

const MAX_LOGO_DIMENSION: u32 = 256;
const LOGO_MIME_TYPE: &str = "image/webp";

#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogoVariant {
    #[default]
    Light,
    Dark,
}

impl LogoVariant {
    fn asset_name(self) -> &'static str {
        match self {
            LogoVariant::Light => "logo",
            LogoVariant::Dark => "logo_dark",
        }
    }

    fn label(self) -> &'static str {
        match self {
            LogoVariant::Light => "light mode logo",
            LogoVariant::Dark => "dark mode logo",
        }
    }
}

#[derive(Deserialize)]
pub struct LogoQuery {
    #[serde(default)]
    variant: LogoVariant,
}

fn server_error(error: impl ToString) -> ApiError {
    crate::http::server_errors::hidden(error)
}

pub async fn variant_updated_at(state: &AppState, variant: LogoVariant) -> Option<String> {
    sqlx::query_as::<_, (String,)>(sql("SELECT updated_at FROM site_assets WHERE asset_name = $1"))
        .bind(variant.asset_name())
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten()
        .map(|(updated_at,)| updated_at)
}

pub async fn logo_updated_at(state: &AppState) -> Option<String> {
    variant_updated_at(state, LogoVariant::Light).await
}

pub async fn dark_logo_updated_at(state: &AppState) -> Option<String> {
    variant_updated_at(state, LogoVariant::Dark).await
}

async fn delete_logo(state: &AppState, variant: LogoVariant) -> Result<(), ApiError> {
    sqlx::query(sql("DELETE FROM site_assets WHERE asset_name = $1"))
        .bind(variant.asset_name())
        .execute(&state.db)
        .await
        .map_err(server_error)?;
    Ok(())
}

pub async fn get_logo(State(state): State<AppState>, Query(query): Query<LogoQuery>) -> Result<impl IntoResponse, ApiError> {
    let logo = sqlx::query_as::<_, (Vec<u8>,)>(sql("SELECT data FROM site_assets WHERE asset_name = $1"))
        .bind(query.variant.asset_name())
        .fetch_optional(&state.db)
        .await
        .map_err(server_error)?;

    match logo {
        Some((data,)) => Ok((
            [
                (header::CONTENT_TYPE, LOGO_MIME_TYPE),
                (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
            ],
            data,
        )),
        None => Err((StatusCode::NOT_FOUND, "No logo uploaded".to_string())),
    }
}

pub async fn upload_logo(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    client: ClientInfo,
    Query(query): Query<LogoQuery>,
    mut multipart: Multipart,
) -> Result<Json<Branding>, ApiError> {
    let admin_id = require_admin(&state, &jar).await?;

    let field = multipart
        .next_field()
        .await
        .map_err(|error| (StatusCode::BAD_REQUEST, error.to_string()))?
        .ok_or((StatusCode::BAD_REQUEST, "No image provided".to_string()))?;
    let source = field
        .bytes()
        .await
        .map_err(|error| (StatusCode::BAD_REQUEST, error.to_string()))?
        .to_vec();

    let compressed = tokio::task::spawn_blocking(move || compress_image(&source, MAX_LOGO_DIMENSION))
        .await
        .map_err(server_error)?
        .map_err(|error| (StatusCode::BAD_REQUEST, error))?;

    let updated_at = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S%.3f").to_string();
    delete_logo(&state, query.variant).await?;
    sqlx::query(sql("INSERT INTO site_assets (asset_name, data, updated_at) VALUES ($1, $2, $3)"))
        .bind(query.variant.asset_name())
        .bind(&compressed)
        .bind(&updated_at)
        .execute(&state.db)
        .await
        .map_err(server_error)?;

    let details = format!("{} uploaded", query.variant.label());
    crate::admin::audit::record(&state, &admin_id, &client, "settings.branding", "", &details).await;
    Ok(Json(current_branding(&state).await))
}

pub async fn remove_logo(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    client: ClientInfo,
    Query(query): Query<LogoQuery>,
) -> Result<Json<Branding>, ApiError> {
    let admin_id = require_admin(&state, &jar).await?;
    delete_logo(&state, query.variant).await?;
    let details = format!("{} removed", query.variant.label());
    crate::admin::audit::record(&state, &admin_id, &client, "settings.branding", "", &details).await;
    Ok(Json(current_branding(&state).await))
}
