use axum::extract::{Multipart, Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::IntoResponse;
use axum::Json;
use serde::{Deserialize, Serialize};

use super::intake::{Intake, SkippedFile};
use super::library::{self, LibraryFamily};
use super::permissions::{self, LibraryAccess};
use super::{google, policy, ApiError, FontScope};
use crate::accounts::client_info::ClientInfo;
use crate::accounts::sessions::CurrentSession;
use crate::AppState;

#[derive(Serialize)]
pub struct LibraryView {
    pub can_edit: bool,
    pub families: Vec<LibraryFamily>,
}

#[derive(Serialize)]
pub struct AddedFonts {
    pub families: Vec<String>,
    pub skipped: Vec<SkippedFile>,
}

#[derive(Deserialize)]
pub struct GoogleSearch {
    pub query: String,
}

#[derive(Deserialize)]
pub struct GoogleImport {
    pub family: String,
}

async fn record_server_change(state: &AppState, access: &LibraryAccess, user_id: &str, client: &ClientInfo, summary: &str) {
    if access.scope == FontScope::Server {
        crate::admin::audit::record(state, user_id, client, "settings.fonts", "", summary).await;
    }
}

pub async fn get_library(
    State(state): State<AppState>,
    session: CurrentSession,
    Path(library): Path<String>,
) -> Result<Json<LibraryView>, ApiError> {
    let access = permissions::resolve(&state, &session.0.user_id, &library).await?;
    let families = library::families(&state, &access.scope).await?;
    Ok(Json(LibraryView { can_edit: access.can_edit, families }))
}

pub async fn upload_fonts(
    State(state): State<AppState>,
    session: CurrentSession,
    client: ClientInfo,
    Path(library): Path<String>,
    mut multipart: Multipart,
) -> Result<Json<AddedFonts>, ApiError> {
    let user_id = session.0.user_id;
    let access = permissions::resolve(&state, &user_id, &library).await?;
    access.require_edit()?;
    let zip_policy = crate::drive::projects::zip_import::policy::load_policy(&state).await;

    let mut intake = Intake::default();
    while let Some(field) = multipart.next_field().await.map_err(|error| (StatusCode::BAD_REQUEST, error.to_string()))? {
        let name = field.file_name().unwrap_or("unnamed").to_string();
        let data = field.bytes().await.map_err(|error| (StatusCode::BAD_REQUEST, error.to_string()))?.to_vec();
        crate::integrations::virus_scan::check(&data, &name).await?;
        if name.to_lowercase().ends_with(".zip") && !zip_policy.enabled {
            return Err((StatusCode::FORBIDDEN, "ZIP uploads are turned off on this server. Upload the font files instead.".to_string()));
        }
        intake.add_upload(&name, data, &zip_policy)?;
    }
    if intake.fonts.is_empty() {
        let message = if intake.skipped.is_empty() { "No font files were found. Upload TTF or OTF files, or a ZIP that contains them." } else { "None of these files can be used as fonts." };
        return Err((StatusCode::BAD_REQUEST, message.to_string()));
    }

    let families = library::add_fonts(&state, &access.scope, &user_id, "upload", intake.fonts).await?;
    record_server_change(&state, &access, &user_id, &client, &format!("added fonts {}", families.join(", "))).await;
    Ok(Json(AddedFonts { families, skipped: intake.skipped }))
}

pub async fn import_google(
    State(state): State<AppState>,
    session: CurrentSession,
    client: ClientInfo,
    Path(library): Path<String>,
    Json(request): Json<GoogleImport>,
) -> Result<Json<AddedFonts>, ApiError> {
    policy::require_google(&state).await?;
    let user_id = session.0.user_id;
    let access = permissions::resolve(&state, &user_id, &library).await?;
    access.require_edit()?;
    let fonts = google::download(&request.family).await?;
    let families = library::add_fonts(&state, &access.scope, &user_id, "google", fonts).await?;
    record_server_change(&state, &access, &user_id, &client, &format!("added Google font {}", request.family)).await;
    Ok(Json(AddedFonts { families, skipped: Vec::new() }))
}

pub async fn delete_family(
    State(state): State<AppState>,
    session: CurrentSession,
    client: ClientInfo,
    Path((library, family_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    let user_id = session.0.user_id;
    let access = permissions::resolve(&state, &user_id, &library).await?;
    access.require_edit()?;
    library::remove_family(&state, &access.scope, &family_id).await?;
    record_server_change(&state, &access, &user_id, &client, "removed a font family").await;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_file(
    State(state): State<AppState>,
    session: CurrentSession,
    client: ClientInfo,
    Path((library, file_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    let user_id = session.0.user_id;
    let access = permissions::resolve(&state, &user_id, &library).await?;
    access.require_edit()?;
    library::remove_file(&state, &access.scope, &file_id).await?;
    record_server_change(&state, &access, &user_id, &client, "removed a font style").await;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn font_file(
    State(state): State<AppState>,
    session: CurrentSession,
    Path(file_id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let (scope, file_name) = library::file_scope(&state, &file_id).await?;
    if !permissions::can_read(&state, &session.0.user_id, &scope).await {
        return Err((StatusCode::NOT_FOUND, "Font not found".to_string()));
    }
    let data = library::file_data(&state, &file_id).await?;
    let content_type = if file_name.to_lowercase().ends_with(".otf") { "font/otf" } else { "font/ttf" };
    Ok(([(header::CONTENT_TYPE, content_type), (header::CACHE_CONTROL, "private, max-age=3600")], data))
}

pub async fn search_google(
    State(state): State<AppState>,
    _session: CurrentSession,
    Query(search): Query<GoogleSearch>,
) -> Result<Json<Vec<google::GoogleFamily>>, ApiError> {
    policy::require_google(&state).await?;
    Ok(Json(google::search(&search.query).await?))
}
