use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use axum_extra::extract::cookie::SignedCookieJar;
use serde::{Deserialize, Serialize};

use crate::accounts::client_info::ClientInfo;
use crate::admin::site_settings::{load_settings, save_settings};
use crate::admin::users::require_admin;
use crate::db::sql;
use crate::AppState;

type ApiError = (StatusCode, String);

const ENABLED_KEY: &str = "homepage.enabled";
const HTML_KEY: &str = "homepage.html";
const SIGNED_IN_KEY: &str = "homepage.signed_in";
const MAX_HTML_BYTES: usize = 200 * 1024;
const RECENT_PACKAGES: i64 = 12;
const STATS_LIFETIME: Duration = Duration::from_secs(60);
const DEFAULT_LOGO_URL: &str = "/logo-mark-dark.svg";
const DEFAULT_DARK_LOGO_URL: &str = "/logo-mark-light.svg";

#[derive(Clone, Serialize, Deserialize)]
pub struct HomepageSettings {
    pub enabled: bool,
    pub signed_in: String,
    pub html: String,
}

#[derive(Clone, Serialize)]
pub struct SiteData {
    pub name: String,
    pub tagline: String,
    pub login_message: String,
    pub logo_url: String,
    pub dark_logo_url: String,
    pub custom_logo: bool,
    pub registration_open: bool,
    pub version: &'static str,
    pub sign_in_url: &'static str,
    pub register_url: &'static str,
}

#[derive(Clone, Serialize)]
pub struct PackageData {
    pub name: String,
    pub namespace: String,
    pub import: String,
    pub description: String,
}

#[derive(Clone, Serialize)]
pub struct StatsData {
    pub users: i64,
    pub teams: i64,
    pub documents: i64,
    pub projects: i64,
    pub packages: i64,
    pub recent_packages: Vec<PackageData>,
}

#[derive(Serialize)]
pub struct TemplateData {
    pub site: SiteData,
    pub stats: StatsData,
}

#[derive(Serialize)]
pub struct HomepageView {
    pub enabled: bool,
    pub signed_in: String,
    pub html: String,
    pub data: TemplateData,
}

fn signed_in_choice(value: &str) -> String {
    if value == "homepage" { "homepage".to_string() } else { "drive".to_string() }
}

pub async fn load(state: &AppState) -> HomepageSettings {
    let settings = load_settings(state, "homepage.").await;
    HomepageSettings {
        enabled: settings.get(ENABLED_KEY).is_some_and(|value| value == "true"),
        signed_in: signed_in_choice(settings.get(SIGNED_IN_KEY).map(String::as_str).unwrap_or_default()),
        html: settings.get(HTML_KEY).cloned().unwrap_or_default(),
    }
}

async fn count(state: &AppState, statement: &'static str) -> i64 {
    sqlx::query_as::<_, (i64,)>(sql(statement)).fetch_one(&state.db).await.map(|(value,)| value).unwrap_or(0)
}

async fn fresh_stats(state: &AppState) -> StatsData {
    let recent_packages = sqlx::query_as::<_, (String, String, Option<String>)>(sql(
        "SELECT COALESCE(h.handle, p.namespace), p.name, p.description FROM packages p \
         LEFT JOIN package_handles h ON h.account_id = p.owner_id \
         WHERE p.visibility = 'public' ORDER BY p.created_at DESC LIMIT $1",
    ))
    .bind(RECENT_PACKAGES)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default()
    .into_iter()
    .map(|(namespace, name, description)| PackageData {
        import: format!("@{namespace}/{name}"),
        namespace,
        name,
        description: description.unwrap_or_default(),
    })
    .collect();
    StatsData {
        users: count(state, "SELECT CAST(COUNT(*) AS BIGINT) FROM users WHERE account_kind = 'user'").await,
        teams: count(state, "SELECT CAST(COUNT(*) AS BIGINT) FROM users WHERE account_kind = 'team'").await,
        documents: count(state, "SELECT CAST(COUNT(*) AS BIGINT) FROM documents WHERE deleted_at IS NULL").await,
        projects: count(state, "SELECT CAST(COUNT(*) AS BIGINT) FROM projects WHERE deleted_at IS NULL").await,
        packages: count(state, "SELECT CAST(COUNT(*) AS BIGINT) FROM packages WHERE visibility = 'public'").await,
        recent_packages,
    }
}

async fn stats(state: &AppState) -> StatsData {
    static CACHE: OnceLock<Mutex<Option<(Instant, StatsData)>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(cached) = cache.lock() {
        if let Some((_, stats)) = cached.as_ref().filter(|(loaded_at, _)| loaded_at.elapsed() < STATS_LIFETIME) {
            return stats.clone();
        }
    }
    let stats = fresh_stats(state).await;
    if let Ok(mut cached) = cache.lock() {
        *cached = Some((Instant::now(), stats.clone()));
    }
    stats
}

async fn site(state: &AppState) -> SiteData {
    let branding = crate::admin::branding::load(state).await;
    let logo = crate::admin::branding::logo_updated_at(state).await;
    let dark_logo = crate::admin::branding::dark_logo_updated_at(state).await;
    let light_url = logo.as_ref().map(|updated| format!("/api/branding/logo?v={updated}"));
    let dark_url = dark_logo.map(|updated| format!("/api/branding/logo?variant=dark&v={updated}"));
    SiteData {
        name: branding.site_name,
        tagline: branding.tagline,
        login_message: branding.login_message,
        custom_logo: logo.is_some(),
        dark_logo_url: dark_url.or_else(|| light_url.clone()).unwrap_or_else(|| DEFAULT_DARK_LOGO_URL.to_string()),
        logo_url: light_url.unwrap_or_else(|| DEFAULT_LOGO_URL.to_string()),
        registration_open: crate::accounts::policy::load_policy(state).await.registration_enabled,
        version: env!("CARGO_PKG_VERSION"),
        sign_in_url: "/login",
        register_url: "/register",
    }
}

pub async fn public_homepage(State(state): State<AppState>) -> Json<HomepageView> {
    let settings = load(&state).await;
    let data = TemplateData { site: site(&state).await, stats: stats(&state).await };
    let html = if settings.enabled { settings.html } else { String::new() };
    Json(HomepageView { enabled: settings.enabled, signed_in: settings.signed_in, html, data })
}

pub async fn get_settings(State(state): State<AppState>, jar: SignedCookieJar) -> Result<Json<HomepageSettings>, ApiError> {
    require_admin(&state, &jar).await?;
    Ok(Json(load(&state).await))
}

pub async fn update_settings(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    client: ClientInfo,
    Json(payload): Json<HomepageSettings>,
) -> Result<Json<HomepageSettings>, ApiError> {
    let admin_id = require_admin(&state, &jar).await?;
    if payload.html.len() > MAX_HTML_BYTES {
        return Err((StatusCode::BAD_REQUEST, "The homepage can be up to 200 KB".to_string()));
    }
    let settings = HomepageSettings { enabled: payload.enabled, signed_in: signed_in_choice(&payload.signed_in), html: payload.html };
    save_settings(
        &state,
        &[
            (ENABLED_KEY, settings.enabled.to_string()),
            (SIGNED_IN_KEY, settings.signed_in.clone()),
            (HTML_KEY, settings.html.clone()),
        ],
    )
    .await
    .map_err(crate::http::server_errors::hidden)?;
    let summary = format!("custom homepage {}, signed-in visitors go to the {}", if settings.enabled { "on" } else { "off" }, settings.signed_in);
    crate::admin::audit::record(&state, &admin_id, &client, "settings.homepage", "", &summary).await;
    Ok(Json(settings))
}
