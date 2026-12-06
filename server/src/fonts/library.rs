use std::collections::BTreeMap;

use axum::http::StatusCode;
use serde::Serialize;
use uuid::Uuid;

use super::{internal_error, ApiError, FontScope};
use crate::db::sql;
use crate::AppState;

#[derive(Serialize)]
pub struct LibraryFile {
    pub id: String,
    pub file_name: String,
    pub weight: i64,
    pub style: String,
    pub size_bytes: i64,
    pub missing: bool,
}

#[derive(Serialize)]
pub struct LibraryFamily {
    pub id: String,
    pub family: String,
    pub source: String,
    pub files: Vec<LibraryFile>,
}

pub struct NewFont {
    pub family: String,
    pub file_name: String,
    pub weight: i64,
    pub style: String,
    pub stretch: i64,
    pub data: Vec<u8>,
}

pub struct StoredFont {
    pub storage_data: Vec<u8>,
    pub storage_key: Option<String>,
    pub size_bytes: i64,
}

type FamilyRow = (String, String, String, Option<String>, Option<String>, Option<i64>, Option<String>, Option<i64>);

pub async fn families(state: &AppState, scope: &FontScope) -> Result<Vec<LibraryFamily>, ApiError> {
    let rows = sqlx::query_as::<_, FamilyRow>(sql(
        "SELECT fam.id, fam.family, fam.source, ff.id, ff.file_name, ff.weight, ff.style, ff.size_bytes \
         FROM font_families fam LEFT JOIN font_files ff ON ff.family_id = fam.id \
         WHERE COALESCE(fam.account_id, '') = $1 ORDER BY fam.family, ff.style, ff.weight",
    ))
    .bind(scope.key())
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;

    let mut grouped: BTreeMap<String, LibraryFamily> = BTreeMap::new();
    for (family_id, family, source, file_id, file_name, weight, style, size_bytes) in rows {
        let entry = grouped
            .entry(family.to_lowercase())
            .or_insert_with(|| LibraryFamily { id: family_id, family, source, files: Vec::new() });
        if let (Some(id), Some(file_name)) = (file_id, file_name) {
            let missing = super::cache::is_missing(&id);
            entry.files.push(LibraryFile {
                id,
                file_name,
                weight: weight.unwrap_or(400),
                style: style.unwrap_or_else(|| "normal".to_string()),
                size_bytes: size_bytes.unwrap_or(0),
                missing,
            });
        }
    }
    Ok(grouped.into_values().collect())
}

pub async fn family_names(state: &AppState, scope: &FontScope) -> Vec<String> {
    sqlx::query_as::<_, (String,)>(sql("SELECT family FROM font_families WHERE COALESCE(account_id, '') = $1 ORDER BY family"))
        .bind(scope.key())
        .fetch_all(&state.db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|(family,)| family)
        .collect()
}

async fn family_id_for(state: &AppState, scope: &FontScope, family: &str, created_by: &str, source: &str) -> Result<String, ApiError> {
    let existing = sqlx::query_as::<_, (String,)>(sql(
        "SELECT id FROM font_families WHERE COALESCE(account_id, '') = $1 AND LOWER(family) = LOWER($2)",
    ))
    .bind(scope.key())
    .bind(family)
    .fetch_optional(&state.db)
    .await
    .map_err(internal_error)?;
    if let Some((id,)) = existing {
        return Ok(id);
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query(sql("INSERT INTO font_families (id, account_id, family, source, created_by) VALUES ($1, $2, $3, $4, $5)"))
        .bind(&id)
        .bind(scope.account_id())
        .bind(family)
        .bind(source)
        .bind(created_by)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(id)
}

async fn remove_same_style(state: &AppState, family_id: &str, font: &NewFont) -> Result<Vec<String>, ApiError> {
    let replaced = sqlx::query_as::<_, (String, Option<String>)>(sql(
        "SELECT id, storage_key FROM font_files WHERE family_id = $1 AND weight = $2 AND style = $3 AND stretch = $4",
    ))
    .bind(family_id)
    .bind(font.weight)
    .bind(&font.style)
    .bind(font.stretch)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;
    for (id, _) in &replaced {
        sqlx::query(sql("DELETE FROM font_files WHERE id = $1"))
            .bind(id)
            .execute(&state.db)
            .await
            .map_err(internal_error)?;
    }
    Ok(replaced.into_iter().filter_map(|(_, key)| key).collect())
}

pub async fn insert_file(state: &AppState, family_id: &str, font: &NewFont, stored: StoredFont) -> Result<(), ApiError> {
    sqlx::query(sql(
        "INSERT INTO font_files (id, family_id, file_name, weight, style, stretch, data, size_bytes, storage_key) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
    ))
    .bind(Uuid::new_v4().to_string())
    .bind(family_id)
    .bind(&font.file_name)
    .bind(font.weight)
    .bind(&font.style)
    .bind(font.stretch)
    .bind(stored.storage_data)
    .bind(stored.size_bytes)
    .bind(stored.storage_key)
    .execute(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(())
}

pub async fn add_fonts(state: &AppState, scope: &FontScope, created_by: &str, source: &str, fonts: Vec<NewFont>) -> Result<Vec<String>, ApiError> {
    if let Some(account_id) = scope.account_id() {
        let total: i64 = fonts.iter().map(|font| font.data.len() as i64).sum();
        crate::accounts::storage::ensure_room(state, account_id, total).await?;
    }
    store_fonts(state, scope, created_by, source, fonts).await
}

pub async fn store_fonts(state: &AppState, scope: &FontScope, created_by: &str, source: &str, fonts: Vec<NewFont>) -> Result<Vec<String>, ApiError> {
    let mut added_families: Vec<String> = Vec::new();
    let mut replaced_keys = Vec::new();
    for mut font in fonts {
        let family_id = family_id_for(state, scope, &font.family, created_by, source).await?;
        replaced_keys.extend(remove_same_style(state, &family_id, &font).await?);
        let stored = state.file_storage.store(std::mem::take(&mut font.data)).await?;
        let stored = StoredFont { storage_data: stored.inline_data, storage_key: stored.storage_key, size_bytes: stored.size_bytes };
        insert_file(state, &family_id, &font, stored).await?;
        if !added_families.iter().any(|name| name.eq_ignore_ascii_case(&font.family)) {
            added_families.push(font.family);
        }
    }
    crate::file_storage::cleanup::remove_unused(state, replaced_keys);
    super::cache::libraries_changed();
    Ok(added_families)
}

async fn storage_keys_of_family(state: &AppState, family_id: &str) -> Vec<String> {
    sqlx::query_as::<_, (String,)>(sql("SELECT storage_key FROM font_files WHERE family_id = $1 AND storage_key IS NOT NULL"))
        .bind(family_id)
        .fetch_all(&state.db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|(key,)| key)
        .collect()
}

async fn delete_family_rows(state: &AppState, family_id: &str) -> Result<(), ApiError> {
    sqlx::query(sql("DELETE FROM font_files WHERE family_id = $1"))
        .bind(family_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    sqlx::query(sql("DELETE FROM font_families WHERE id = $1"))
        .bind(family_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(())
}

fn not_found() -> ApiError {
    (StatusCode::NOT_FOUND, "Font not found".to_string())
}

pub async fn remove_family(state: &AppState, scope: &FontScope, family_id: &str) -> Result<(), ApiError> {
    let owned = sqlx::query_as::<_, (String,)>(sql("SELECT id FROM font_families WHERE id = $1 AND COALESCE(account_id, '') = $2"))
        .bind(family_id)
        .bind(scope.key())
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?;
    if owned.is_none() {
        return Err(not_found());
    }
    let keys = storage_keys_of_family(state, family_id).await;
    delete_family_rows(state, family_id).await?;
    crate::file_storage::cleanup::remove_unused(state, keys);
    super::cache::libraries_changed();
    Ok(())
}

pub async fn remove_file(state: &AppState, scope: &FontScope, file_id: &str) -> Result<(), ApiError> {
    let (family_id, storage_key) = sqlx::query_as::<_, (String, Option<String>)>(sql(
        "SELECT ff.family_id, ff.storage_key FROM font_files ff INNER JOIN font_families fam ON fam.id = ff.family_id \
         WHERE ff.id = $1 AND COALESCE(fam.account_id, '') = $2",
    ))
    .bind(file_id)
    .bind(scope.key())
    .fetch_optional(&state.db)
    .await
    .map_err(internal_error)?
    .ok_or_else(not_found)?;

    sqlx::query(sql("DELETE FROM font_files WHERE id = $1"))
        .bind(file_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    let (remaining,) = sqlx::query_as::<_, (i64,)>(sql("SELECT CAST(COUNT(*) AS BIGINT) FROM font_files WHERE family_id = $1"))
        .bind(&family_id)
        .fetch_one(&state.db)
        .await
        .map_err(internal_error)?;
    if remaining == 0 {
        delete_family_rows(state, &family_id).await?;
    }
    crate::file_storage::cleanup::remove_unused(state, storage_key.into_iter().collect());
    super::cache::libraries_changed();
    Ok(())
}

pub async fn file_scope(state: &AppState, file_id: &str) -> Result<(FontScope, String), ApiError> {
    let (account_id, file_name) = sqlx::query_as::<_, (Option<String>, String)>(sql(
        "SELECT fam.account_id, ff.file_name FROM font_files ff INNER JOIN font_families fam ON fam.id = ff.family_id WHERE ff.id = $1",
    ))
    .bind(file_id)
    .fetch_optional(&state.db)
    .await
    .map_err(internal_error)?
    .ok_or_else(not_found)?;
    let scope = account_id.map_or(FontScope::Server, FontScope::Account);
    Ok((scope, file_name))
}

pub async fn file_data(state: &AppState, file_id: &str) -> Result<Vec<u8>, ApiError> {
    let (data, storage_key) = sqlx::query_as::<_, (Vec<u8>, Option<String>)>(sql("SELECT data, storage_key FROM font_files WHERE id = $1"))
        .bind(file_id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?
        .ok_or_else(not_found)?;
    state.file_storage.load(data, storage_key).await
}
