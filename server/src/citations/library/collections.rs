use axum::http::StatusCode;
use serde::Serialize;
use uuid::Uuid;

use crate::citations::{internal_error, ApiError};
use crate::db::sql;
use crate::AppState;

const MAX_NAME_LENGTH: usize = 120;
const MAX_COLLECTIONS: usize = 500;

#[derive(Serialize)]
pub struct Collection {
    pub id: String,
    pub name: String,
}

pub fn clean_name(name: &str) -> Result<String, ApiError> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME_LENGTH {
        return Err((StatusCode::BAD_REQUEST, format!("A collection name needs 1 to {MAX_NAME_LENGTH} characters")));
    }
    Ok(name.to_string())
}

pub async fn list(state: &AppState, account_id: &str) -> Result<Vec<Collection>, ApiError> {
    Ok(sqlx::query_as::<_, (String, String)>(sql("SELECT id, name FROM reference_collections WHERE account_id = $1 ORDER BY name"))
        .bind(account_id)
        .fetch_all(&state.db)
        .await
        .map_err(internal_error)?
        .into_iter()
        .map(|(id, name)| Collection { id, name })
        .collect())
}

pub async fn require_owned(state: &AppState, account_id: &str, collection_id: &str) -> Result<(), ApiError> {
    sqlx::query_as::<_, (String,)>(sql("SELECT id FROM reference_collections WHERE id = $1 AND account_id = $2"))
        .bind(collection_id)
        .bind(account_id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?
        .map(|_| ())
        .ok_or((StatusCode::NOT_FOUND, "Collection not found".to_string()))
}

pub async fn create(state: &AppState, account_id: &str, name: &str) -> Result<Collection, ApiError> {
    let name = clean_name(name)?;
    if list(state, account_id).await?.len() >= MAX_COLLECTIONS {
        return Err((StatusCode::BAD_REQUEST, format!("A library can have up to {MAX_COLLECTIONS} collections")));
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query(sql("INSERT INTO reference_collections (id, account_id, name) VALUES ($1, $2, $3)"))
        .bind(&id)
        .bind(account_id)
        .bind(&name)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(Collection { id, name })
}

pub async fn rename(state: &AppState, account_id: &str, collection_id: &str, name: &str) -> Result<(), ApiError> {
    let name = clean_name(name)?;
    require_owned(state, account_id, collection_id).await?;
    sqlx::query(sql("UPDATE reference_collections SET name = $1 WHERE id = $2"))
        .bind(&name)
        .bind(collection_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(())
}

pub async fn delete(state: &AppState, account_id: &str, collection_id: &str) -> Result<(), ApiError> {
    require_owned(state, account_id, collection_id).await?;
    sqlx::query(sql("DELETE FROM reference_collection_items WHERE collection_id = $1"))
        .bind(collection_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    sqlx::query(sql("DELETE FROM reference_collections WHERE id = $1"))
        .bind(collection_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(())
}

pub async fn set_membership(state: &AppState, account_id: &str, collection_id: &str, item_ids: &[String], add: bool) -> Result<(), ApiError> {
    require_owned(state, account_id, collection_id).await?;
    for item_id in item_ids {
        sqlx::query(sql("DELETE FROM reference_collection_items WHERE collection_id = $1 AND item_id = $2"))
            .bind(collection_id)
            .bind(item_id)
            .execute(&state.db)
            .await
            .map_err(internal_error)?;
        if !add {
            continue;
        }
        let owned = sqlx::query_as::<_, (String,)>(sql("SELECT id FROM reference_items WHERE id = $1 AND account_id = $2"))
            .bind(item_id)
            .bind(account_id)
            .fetch_optional(&state.db)
            .await
            .map_err(internal_error)?;
        if owned.is_some() {
            sqlx::query(sql("INSERT INTO reference_collection_items (collection_id, item_id) VALUES ($1, $2)"))
                .bind(collection_id)
                .bind(item_id)
                .execute(&state.db)
                .await
                .map_err(internal_error)?;
        }
    }
    Ok(())
}
