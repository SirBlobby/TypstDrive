use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use super::item_kind::{require_open, ItemKind};
use crate::accounts::signed_in::SignedInUser;
use crate::db::sql;
use crate::AppState;

type ApiError = (StatusCode, String);

const MAX_NAME_LENGTH: usize = 40;
const MAX_TAGS_PER_USER: i64 = 200;
const DEFAULT_COLOR: &str = "#64748b";

#[derive(Serialize, FromRow)]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub color: String,
}

#[derive(Serialize, FromRow)]
pub struct TaggedItem {
    pub tag_id: String,
    pub item_kind: String,
    pub item_id: String,
}

#[derive(Serialize)]
pub struct TagOverview {
    pub tags: Vec<Tag>,
    pub items: Vec<TaggedItem>,
}

#[derive(Deserialize)]
pub struct TagRequest {
    pub name: Option<String>,
    pub color: Option<String>,
}

fn internal_error(error: impl ToString) -> ApiError {
    crate::http::server_errors::hidden(error)
}

fn clean_name(name: &str) -> Result<String, ApiError> {
    let name = name.trim();
    if name.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Give the tag a name".to_string()));
    }
    if name.chars().count() > MAX_NAME_LENGTH {
        return Err((StatusCode::BAD_REQUEST, format!("Tag names can be up to {MAX_NAME_LENGTH} characters")));
    }
    Ok(name.to_string())
}

fn clean_color(color: Option<&str>) -> Result<String, ApiError> {
    let color = color.map(str::trim).filter(|color| !color.is_empty()).unwrap_or(DEFAULT_COLOR).to_lowercase();
    let valid = color.len() == 7 && color.starts_with('#') && color[1..].chars().all(|character| character.is_ascii_hexdigit());
    if valid { Ok(color) } else { Err((StatusCode::BAD_REQUEST, "Colors look like #1e66f5".to_string())) }
}

async fn owned_tag(state: &AppState, tag_id: &str, user_id: &str) -> Result<Tag, ApiError> {
    sqlx::query_as::<_, Tag>(sql("SELECT id, name, color FROM tags WHERE id = $1 AND user_id = $2"))
        .bind(tag_id)
        .bind(user_id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?
        .ok_or((StatusCode::NOT_FOUND, "Tag not found".to_string()))
}

async fn name_taken(state: &AppState, user_id: &str, name: &str, except_id: Option<&str>) -> Result<bool, ApiError> {
    let existing = sqlx::query_as::<_, (String,)>(sql("SELECT id FROM tags WHERE user_id = $1 AND LOWER(name) = LOWER($2)"))
        .bind(user_id)
        .bind(name)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(existing.is_some_and(|(id,)| Some(id.as_str()) != except_id))
}

pub async fn list_tags(State(state): State<AppState>, SignedInUser(user_id): SignedInUser) -> Result<Json<TagOverview>, ApiError> {
    let tags = sqlx::query_as::<_, Tag>(sql("SELECT id, name, color FROM tags WHERE user_id = $1 ORDER BY LOWER(name)"))
        .bind(&user_id)
        .fetch_all(&state.db)
        .await
        .map_err(internal_error)?;
    let items = sqlx::query_as::<_, TaggedItem>(sql(
        "SELECT item_tags.tag_id, item_tags.item_kind, item_tags.item_id FROM item_tags \
         INNER JOIN tags ON tags.id = item_tags.tag_id WHERE tags.user_id = $1",
    ))
    .bind(&user_id)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(Json(TagOverview { tags, items }))
}

pub async fn create_tag(
    State(state): State<AppState>,
    SignedInUser(user_id): SignedInUser,
    Json(request): Json<TagRequest>,
) -> Result<Json<Tag>, ApiError> {
    let name = clean_name(request.name.as_deref().unwrap_or_default())?;
    let color = clean_color(request.color.as_deref())?;
    let (count,) = sqlx::query_as::<_, (i64,)>(sql("SELECT CAST(COUNT(*) AS BIGINT) FROM tags WHERE user_id = $1"))
        .bind(&user_id)
        .fetch_one(&state.db)
        .await
        .map_err(internal_error)?;
    if count >= MAX_TAGS_PER_USER {
        return Err((StatusCode::BAD_REQUEST, format!("You can have up to {MAX_TAGS_PER_USER} tags")));
    }
    if name_taken(&state, &user_id, &name, None).await? {
        return Err((StatusCode::CONFLICT, "You already have a tag with this name".to_string()));
    }
    let tag = Tag { id: Uuid::new_v4().to_string(), name, color };
    sqlx::query(sql("INSERT INTO tags (id, user_id, name, color) VALUES ($1, $2, $3, $4)"))
        .bind(&tag.id)
        .bind(&user_id)
        .bind(&tag.name)
        .bind(&tag.color)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(Json(tag))
}

pub async fn update_tag(
    State(state): State<AppState>,
    SignedInUser(user_id): SignedInUser,
    Path(tag_id): Path<String>,
    Json(request): Json<TagRequest>,
) -> Result<Json<Tag>, ApiError> {
    let current = owned_tag(&state, &tag_id, &user_id).await?;
    let name = match request.name.as_deref() {
        Some(name) => clean_name(name)?,
        None => current.name,
    };
    let color = match request.color.as_deref() {
        Some(color) => clean_color(Some(color))?,
        None => current.color,
    };
    if name_taken(&state, &user_id, &name, Some(&tag_id)).await? {
        return Err((StatusCode::CONFLICT, "You already have a tag with this name".to_string()));
    }
    sqlx::query(sql("UPDATE tags SET name = $1, color = $2 WHERE id = $3 AND user_id = $4"))
        .bind(&name)
        .bind(&color)
        .bind(&tag_id)
        .bind(&user_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(Json(Tag { id: tag_id, name, color }))
}

pub async fn delete_tag(State(state): State<AppState>, SignedInUser(user_id): SignedInUser, Path(tag_id): Path<String>) -> Result<StatusCode, ApiError> {
    owned_tag(&state, &tag_id, &user_id).await?;
    sqlx::query(sql("DELETE FROM item_tags WHERE tag_id = $1"))
        .bind(&tag_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    sqlx::query(sql("DELETE FROM tags WHERE id = $1 AND user_id = $2"))
        .bind(&tag_id)
        .bind(&user_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn tag_item(
    State(state): State<AppState>,
    SignedInUser(user_id): SignedInUser,
    Path((tag_id, kind, item_id)): Path<(String, String, String)>,
) -> Result<StatusCode, ApiError> {
    owned_tag(&state, &tag_id, &user_id).await?;
    let kind = ItemKind::parse(&kind)?;
    require_open(&state, kind, &item_id, &user_id).await?;
    sqlx::query(sql("DELETE FROM item_tags WHERE tag_id = $1 AND item_kind = $2 AND item_id = $3"))
        .bind(&tag_id)
        .bind(kind.as_str())
        .bind(&item_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    sqlx::query(sql("INSERT INTO item_tags (tag_id, item_kind, item_id) VALUES ($1, $2, $3)"))
        .bind(&tag_id)
        .bind(kind.as_str())
        .bind(&item_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn untag_item(
    State(state): State<AppState>,
    SignedInUser(user_id): SignedInUser,
    Path((tag_id, kind, item_id)): Path<(String, String, String)>,
) -> Result<StatusCode, ApiError> {
    owned_tag(&state, &tag_id, &user_id).await?;
    let kind = ItemKind::parse(&kind)?;
    sqlx::query(sql("DELETE FROM item_tags WHERE tag_id = $1 AND item_kind = $2 AND item_id = $3"))
        .bind(&tag_id)
        .bind(kind.as_str())
        .bind(&item_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}
