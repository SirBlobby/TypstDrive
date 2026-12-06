use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::IntoResponse;
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::access::{self, LibraryAccess, PERSONAL_LIBRARY};
use super::collections::{self, Collection};
use super::diff::{diff, Diff};
use super::imports::{self, ApplyRequest, ApplySummary, ImportSource};
use super::refresh::library_changed;
use super::store::{self, NewItem, ReferenceItem};
use crate::accounts::sessions::CurrentSession;
use crate::accounts::signed_in::SignedInUser;
use crate::citations::format::{render_library, BibliographyFormat};
use crate::citations::ApiError;
use crate::AppState;

#[derive(Serialize)]
pub struct LibrarySummary {
    pub id: String,
    pub name: String,
    pub is_team: bool,
    pub can_edit: bool,
}

#[derive(Serialize)]
pub struct LibraryView {
    pub account_id: String,
    pub can_edit: bool,
    pub items: Vec<ReferenceItem>,
    pub collections: Vec<Collection>,
}

#[derive(Deserialize)]
pub struct ItemRequest {
    pub csl: Value,
    pub collection_id: Option<String>,
}

#[derive(Deserialize)]
pub struct LookupRequest {
    pub identifier: String,
    pub collection_id: Option<String>,
}

#[derive(Deserialize)]
pub struct IdsRequest {
    pub ids: Vec<String>,
}

#[derive(Deserialize)]
pub struct NameRequest {
    pub name: String,
}

#[derive(Deserialize)]
pub struct MembershipRequest {
    pub ids: Vec<String>,
    pub add: bool,
}

#[derive(Deserialize)]
pub struct ExportQuery {
    pub format: String,
    pub collection: Option<String>,
}

#[derive(Serialize)]
pub struct AddedItem {
    pub id: String,
}

async fn editable(state: &AppState, session: &CurrentSession, library: &str) -> Result<LibraryAccess, ApiError> {
    let access = access::resolve(state, &session.0.user_id, library).await?;
    access.require_edit()?;
    Ok(access)
}

async fn add_to_collection(state: &AppState, access: &LibraryAccess, collection_id: Option<String>, ids: &[String]) -> Result<(), ApiError> {
    match collection_id.filter(|id| !id.is_empty()) {
        Some(collection_id) => collections::set_membership(state, &access.account_id, &collection_id, ids, true).await,
        None => Ok(()),
    }
}

pub async fn libraries(State(state): State<AppState>, session: CurrentSession) -> Result<Json<Vec<LibrarySummary>>, ApiError> {
    let user_id = session.0.user_id;
    let mut libraries = vec![LibrarySummary { id: PERSONAL_LIBRARY.to_string(), name: "My references".to_string(), is_team: false, can_edit: true }];
    for team in crate::teams::handlers::user_teams(&state, &user_id).await.map_err(crate::citations::internal_error)? {
        let can_edit = crate::teams::TeamRole::parse(&team.role).is_some_and(crate::teams::TeamRole::can_change_content);
        libraries.push(LibrarySummary { id: team.id, name: team.name, is_team: true, can_edit });
    }
    Ok(Json(libraries))
}

pub async fn get_library(State(state): State<AppState>, session: CurrentSession, Path(library): Path<String>) -> Result<Json<LibraryView>, ApiError> {
    let access = access::resolve(&state, &session.0.user_id, &library).await?;
    Ok(Json(LibraryView {
        items: store::list(&state, &access.account_id).await?,
        collections: collections::list(&state, &access.account_id).await?,
        account_id: access.account_id,
        can_edit: access.can_edit,
    }))
}

pub async fn add_item(
    State(state): State<AppState>,
    session: CurrentSession,
    Path(library): Path<String>,
    Json(request): Json<ItemRequest>,
) -> Result<Json<AddedItem>, ApiError> {
    let access = editable(&state, &session, &library).await?;
    let ids = store::insert_many(&state, &access.account_id, &session.0.user_id, vec![NewItem { csl: request.csl, source: "manual", zotero: None }]).await?;
    add_to_collection(&state, &access, request.collection_id, &ids).await?;
    library_changed(&state, &access.account_id);
    Ok(Json(AddedItem { id: ids.into_iter().next().unwrap_or_default() }))
}

pub async fn look_up_item(
    State(state): State<AppState>,
    session: CurrentSession,
    SignedInUser(signed_in_id): SignedInUser,
    Path(library): Path<String>,
    Json(request): Json<LookupRequest>,
) -> Result<Json<AddedItem>, ApiError> {
    let access = editable(&state, &session, &library).await?;
    let csl = crate::citations::entries::look_up(&state, &signed_in_id, &request.identifier).await?;
    let ids = store::insert_many(&state, &access.account_id, &session.0.user_id, vec![NewItem { csl, source: "lookup", zotero: None }]).await?;
    add_to_collection(&state, &access, request.collection_id, &ids).await?;
    library_changed(&state, &access.account_id);
    Ok(Json(AddedItem { id: ids.into_iter().next().unwrap_or_default() }))
}

pub async fn update_item(
    State(state): State<AppState>,
    session: CurrentSession,
    Path((library, item_id)): Path<(String, String)>,
    Json(request): Json<ItemRequest>,
) -> Result<StatusCode, ApiError> {
    let access = editable(&state, &session, &library).await?;
    store::update(&state, &access.account_id, &item_id, request.csl, None).await?;
    library_changed(&state, &access.account_id);
    Ok(StatusCode::NO_CONTENT)
}

pub async fn remove_items(
    State(state): State<AppState>,
    session: CurrentSession,
    Path(library): Path<String>,
    Json(request): Json<IdsRequest>,
) -> Result<StatusCode, ApiError> {
    let access = editable(&state, &session, &library).await?;
    store::remove(&state, &access.account_id, &request.ids).await?;
    library_changed(&state, &access.account_id);
    Ok(StatusCode::NO_CONTENT)
}

pub async fn create_collection(
    State(state): State<AppState>,
    session: CurrentSession,
    Path(library): Path<String>,
    Json(request): Json<NameRequest>,
) -> Result<Json<Collection>, ApiError> {
    let access = editable(&state, &session, &library).await?;
    Ok(Json(collections::create(&state, &access.account_id, &request.name).await?))
}

pub async fn rename_collection(
    State(state): State<AppState>,
    session: CurrentSession,
    Path((library, collection_id)): Path<(String, String)>,
    Json(request): Json<NameRequest>,
) -> Result<StatusCode, ApiError> {
    let access = editable(&state, &session, &library).await?;
    collections::rename(&state, &access.account_id, &collection_id, &request.name).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_collection(
    State(state): State<AppState>,
    session: CurrentSession,
    Path((library, collection_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    let access = editable(&state, &session, &library).await?;
    collections::delete(&state, &access.account_id, &collection_id).await?;
    library_changed(&state, &access.account_id);
    Ok(StatusCode::NO_CONTENT)
}

pub async fn change_membership(
    State(state): State<AppState>,
    session: CurrentSession,
    Path((library, collection_id)): Path<(String, String)>,
    Json(request): Json<MembershipRequest>,
) -> Result<StatusCode, ApiError> {
    let access = editable(&state, &session, &library).await?;
    collections::set_membership(&state, &access.account_id, &collection_id, &request.ids, request.add).await?;
    library_changed(&state, &access.account_id);
    Ok(StatusCode::NO_CONTENT)
}

pub async fn preview_import(
    State(state): State<AppState>,
    session: CurrentSession,
    SignedInUser(signed_in_id): SignedInUser,
    Path(library): Path<String>,
    Json(source): Json<ImportSource>,
) -> Result<Json<Diff>, ApiError> {
    let access = editable(&state, &session, &library).await?;
    let incoming = imports::incoming_items(&state, &signed_in_id, source).await?;
    let current = store::list(&state, &access.account_id).await?;
    Ok(Json(diff(&current, incoming.items, incoming.removal_scope.as_deref())))
}

pub async fn apply_import(
    State(state): State<AppState>,
    session: CurrentSession,
    Path(library): Path<String>,
    Json(request): Json<ApplyRequest>,
) -> Result<Json<ApplySummary>, ApiError> {
    let access = editable(&state, &session, &library).await?;
    let summary = imports::apply(&state, &access.account_id, &session.0.user_id, request).await?;
    library_changed(&state, &access.account_id);
    Ok(Json(summary))
}

pub async fn export(
    State(state): State<AppState>,
    session: CurrentSession,
    Path(library): Path<String>,
    Query(query): Query<ExportQuery>,
) -> Result<impl IntoResponse, ApiError> {
    let access = access::resolve(&state, &session.0.user_id, &library).await?;
    let format = BibliographyFormat::parse(&query.format)?;
    let collection = query.collection.filter(|id| !id.is_empty());
    if let Some(collection_id) = &collection {
        collections::require_owned(&state, &access.account_id, collection_id).await?;
    }
    let items = store::items_for_render(&state, &access.account_id, collection.as_deref()).await?;
    let (text, _) = render_library(format, &items);
    let file_name = if format == BibliographyFormat::Bibtex { "references.bib" } else { "references.yml" };
    Ok((
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8".to_string()), (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{file_name}\""))],
        text,
    ))
}
