use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::IntoResponse;
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::accounts::signed_in::SignedInUser;
use crate::db::sql;
use crate::sharing::access::document_role;
use crate::teams::membership;
use crate::AppState;

type ApiError = (StatusCode, String);

const MAX_LIBRARY_BYTES: usize = 2 * 1024 * 1024;

#[derive(Deserialize)]
pub struct LibraryQuery {
    document_id: Option<String>,
}

#[derive(Serialize)]
pub struct LibraryView {
    account_id: String,
    team_name: Option<String>,
    items: Value,
    can_edit: bool,
}

#[derive(Deserialize)]
pub struct LibraryUpdate {
    account_id: String,
    items: Value,
}

#[derive(Serialize)]
pub struct DrawingTemplate {
    id: String,
    title: String,
}

fn internal_error(error: impl ToString) -> ApiError {
    crate::http::server_errors::hidden(error)
}

async fn drawing_owner(state: &AppState, document_id: &str, user_id: &str) -> Result<String, ApiError> {
    let user = Some(user_id.to_string());
    let Some((document, _)) = document_role(state, document_id, &user).await else {
        return Err((StatusCode::NOT_FOUND, "Drawing not found".to_string()));
    };
    if document.language.as_deref() != Some("drawing") {
        return Err((StatusCode::BAD_REQUEST, "This is not a drawing".to_string()));
    }
    Ok(document.owner_id)
}

async fn team_name(state: &AppState, team_id: &str) -> Option<String> {
    sqlx::query_as::<_, (String,)>(sql("SELECT name FROM teams WHERE id = $1"))
        .bind(team_id)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten()
        .map(|(name,)| name)
}

async fn stored_items(state: &AppState, account_id: &str) -> Result<Value, ApiError> {
    let row = sqlx::query_as::<_, (String,)>(sql("SELECT items FROM drawing_libraries WHERE account_id = $1"))
        .bind(account_id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(row.and_then(|(items,)| serde_json::from_str(&items).ok()).unwrap_or_else(|| Value::Array(Vec::new())))
}

async fn can_edit_library(state: &AppState, account_id: &str, user_id: &str) -> bool {
    account_id == user_id || membership(state, account_id, user_id).await.is_some_and(|role| role.can_change_content())
}

pub async fn get_library(
    State(state): State<AppState>,
    SignedInUser(user_id): SignedInUser,
    Query(query): Query<LibraryQuery>,
) -> Result<Json<LibraryView>, ApiError> {
    let mut account_id = user_id.clone();
    let mut name = None;
    if let Some(document_id) = query.document_id.as_deref() {
        let owner_id = drawing_owner(&state, document_id, &user_id).await?;
        if owner_id != user_id && membership(&state, &owner_id, &user_id).await.is_some() {
            name = team_name(&state, &owner_id).await;
            account_id = owner_id;
        }
    }
    let can_edit = can_edit_library(&state, &account_id, &user_id).await;
    let items = stored_items(&state, &account_id).await?;
    Ok(Json(LibraryView { account_id, team_name: name, items, can_edit }))
}

pub async fn save_library(
    State(state): State<AppState>,
    SignedInUser(user_id): SignedInUser,
    Json(update): Json<LibraryUpdate>,
) -> Result<StatusCode, ApiError> {
    if !can_edit_library(&state, &update.account_id, &user_id).await {
        return Err((StatusCode::FORBIDDEN, "You cannot change this library".to_string()));
    }
    if !update.items.is_array() {
        return Err((StatusCode::BAD_REQUEST, "The library must be a list".to_string()));
    }
    let items = update.items.to_string();
    if items.len() > MAX_LIBRARY_BYTES {
        return Err((StatusCode::PAYLOAD_TOO_LARGE, "The library is larger than 2 MB".to_string()));
    }
    sqlx::query(sql("DELETE FROM drawing_libraries WHERE account_id = $1"))
        .bind(&update.account_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    sqlx::query(sql("INSERT INTO drawing_libraries (account_id, items, updated_at) VALUES ($1, $2, $3)"))
        .bind(&update.account_id)
        .bind(&items)
        .bind(crate::db::timestamp_now())
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_templates(State(state): State<AppState>, SignedInUser(user_id): SignedInUser) -> Result<Json<Vec<DrawingTemplate>>, ApiError> {
    let rows = sqlx::query_as::<_, (String,)>(sql(
        "SELECT drawing_templates.document_id FROM drawing_templates \
         INNER JOIN documents ON documents.id = drawing_templates.document_id \
         WHERE documents.deleted_at IS NULL ORDER BY LOWER(documents.title)",
    ))
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;
    let user = Some(user_id);
    let mut templates = Vec::new();
    for (document_id,) in rows {
        if let Some((document, _)) = document_role(&state, &document_id, &user).await {
            templates.push(DrawingTemplate { id: document.id, title: document.title });
        }
    }
    Ok(Json(templates))
}

async fn require_editable_drawing(state: &AppState, document_id: &str, user_id: &str) -> Result<(), ApiError> {
    let user = Some(user_id.to_string());
    match document_role(state, document_id, &user).await {
        Some((document, role)) if document.language.as_deref() == Some("drawing") && role.can_edit() => Ok(()),
        Some(_) => Err((StatusCode::FORBIDDEN, "Only people who can edit the drawing can change this".to_string())),
        None => Err((StatusCode::NOT_FOUND, "Drawing not found".to_string())),
    }
}

pub async fn mark_template(State(state): State<AppState>, SignedInUser(user_id): SignedInUser, Path(document_id): Path<String>) -> Result<StatusCode, ApiError> {
    require_editable_drawing(&state, &document_id, &user_id).await?;
    sqlx::query(sql("DELETE FROM drawing_templates WHERE document_id = $1"))
        .bind(&document_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    sqlx::query(sql("INSERT INTO drawing_templates (document_id) VALUES ($1)"))
        .bind(&document_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn unmark_template(State(state): State<AppState>, SignedInUser(user_id): SignedInUser, Path(document_id): Path<String>) -> Result<StatusCode, ApiError> {
    require_editable_drawing(&state, &document_id, &user_id).await?;
    sqlx::query(sql("DELETE FROM drawing_templates WHERE document_id = $1"))
        .bind(&document_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn is_template(State(state): State<AppState>, SignedInUser(user_id): SignedInUser, Path(document_id): Path<String>) -> Result<Json<bool>, ApiError> {
    drawing_owner(&state, &document_id, &user_id).await?;
    let row = sqlx::query_as::<_, (String,)>(sql("SELECT document_id FROM drawing_templates WHERE document_id = $1"))
        .bind(&document_id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(Json(row.is_some()))
}

pub async fn scene(State(state): State<AppState>, SignedInUser(user_id): SignedInUser, Path(document_id): Path<String>) -> Result<impl IntoResponse, ApiError> {
    drawing_owner(&state, &document_id, &user_id).await?;
    let file = super::drawings::current_file(&state, &document_id)
        .await
        .ok_or((StatusCode::NOT_FOUND, "The drawing has no content yet".to_string()))?;
    Ok(([(header::CONTENT_TYPE, "application/json")], file))
}
