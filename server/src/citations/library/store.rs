use std::collections::{HashMap, HashSet};

use axum::http::StatusCode;
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use crate::citations::csl::{base_key, unique_key, CslItem};
use crate::citations::{internal_error, ApiError};
use crate::db::{sql, timestamp_now};
use crate::AppState;

pub const MAX_ITEMS_PER_LIBRARY: usize = 20_000;
const MAX_CSL_BYTES: usize = 100_000;

#[derive(Serialize, Clone)]
pub struct ReferenceItem {
    pub id: String,
    pub citation_key: String,
    pub csl: Value,
    pub source: String,
    pub zotero_library: Option<String>,
    pub zotero_key: Option<String>,
    pub zotero_version: Option<i64>,
    pub collections: Vec<String>,
    pub updated_at: Option<String>,
}

#[derive(Clone, Default)]
pub struct ZoteroLink {
    pub library: String,
    pub key: String,
    pub version: i64,
}

type ItemRow = (String, String, String, String, Option<String>, Option<String>, Option<i64>, Option<String>, String);

fn parse_csl(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or(Value::Object(Default::default()))
}

pub fn check_csl(csl: &Value) -> Result<(), ApiError> {
    if !csl.is_object() {
        return Err((StatusCode::BAD_REQUEST, "A reference must be a CSL JSON object".to_string()));
    }
    if csl.to_string().len() > MAX_CSL_BYTES {
        return Err((StatusCode::BAD_REQUEST, "This reference is too large".to_string()));
    }
    Ok(())
}

async fn collection_links(state: &AppState, account_id: &str) -> HashMap<String, Vec<String>> {
    let rows = sqlx::query_as::<_, (String, String)>(sql(
        "SELECT ci.item_id, ci.collection_id FROM reference_collection_items ci \
         INNER JOIN reference_collections c ON c.id = ci.collection_id WHERE c.account_id = $1",
    ))
    .bind(account_id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();
    let mut links: HashMap<String, Vec<String>> = HashMap::new();
    for (item_id, collection_id) in rows {
        links.entry(item_id).or_default().push(collection_id);
    }
    links
}

pub async fn list(state: &AppState, account_id: &str) -> Result<Vec<ReferenceItem>, ApiError> {
    let rows = sqlx::query_as::<_, ItemRow>(sql(
        "SELECT id, citation_key, csl, source, zotero_library, zotero_key, zotero_version, updated_at, created_at \
         FROM reference_items WHERE account_id = $1 ORDER BY citation_key",
    ))
    .bind(account_id)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;
    let mut links = collection_links(state, account_id).await;
    Ok(rows
        .into_iter()
        .map(|(id, citation_key, csl, source, zotero_library, zotero_key, zotero_version, updated_at, created_at)| ReferenceItem {
            collections: links.remove(&id).unwrap_or_default(),
            id,
            citation_key,
            csl: parse_csl(&csl),
            source,
            zotero_library,
            zotero_key,
            zotero_version,
            updated_at: updated_at.or(Some(created_at)),
        })
        .collect())
}

async fn taken_keys(state: &AppState, account_id: &str) -> Result<HashSet<String>, ApiError> {
    Ok(sqlx::query_as::<_, (String,)>(sql("SELECT citation_key FROM reference_items WHERE account_id = $1"))
        .bind(account_id)
        .fetch_all(&state.db)
        .await
        .map_err(internal_error)?
        .into_iter()
        .map(|(key,)| key)
        .collect())
}

fn without_key(mut csl: Value) -> Value {
    if let Some(object) = csl.as_object_mut() {
        object.remove("citation-key");
        object.remove("id");
    }
    csl
}

pub struct NewItem {
    pub csl: Value,
    pub source: &'static str,
    pub zotero: Option<ZoteroLink>,
}

pub async fn insert_many(state: &AppState, account_id: &str, created_by: &str, items: Vec<NewItem>) -> Result<Vec<String>, ApiError> {
    let mut taken = taken_keys(state, account_id).await?;
    if taken.len() + items.len() > MAX_ITEMS_PER_LIBRARY {
        return Err((StatusCode::BAD_REQUEST, format!("A library can hold up to {MAX_ITEMS_PER_LIBRARY} references")));
    }
    let mut ids = Vec::with_capacity(items.len());
    for item in items {
        check_csl(&item.csl)?;
        let key = unique_key(&base_key(&CslItem::new(&item.csl)), &mut taken);
        let id = Uuid::new_v4().to_string();
        let zotero = item.zotero.unwrap_or_default();
        let has_zotero = !zotero.key.is_empty();
        sqlx::query(sql(
            "INSERT INTO reference_items (id, account_id, citation_key, csl, source, zotero_library, zotero_key, zotero_version, created_by, updated_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        ))
        .bind(&id)
        .bind(account_id)
        .bind(&key)
        .bind(without_key(item.csl).to_string())
        .bind(item.source)
        .bind(has_zotero.then(|| zotero.library.clone()))
        .bind(has_zotero.then(|| zotero.key.clone()))
        .bind(has_zotero.then_some(zotero.version))
        .bind(created_by)
        .bind(timestamp_now())
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
        ids.push(id);
    }
    Ok(ids)
}

async fn current_key(state: &AppState, account_id: &str, item_id: &str) -> Result<String, ApiError> {
    sqlx::query_as::<_, (String,)>(sql("SELECT citation_key FROM reference_items WHERE id = $1 AND account_id = $2"))
        .bind(item_id)
        .bind(account_id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?
        .map(|(key,)| key)
        .ok_or((StatusCode::NOT_FOUND, "Reference not found".to_string()))
}

pub async fn update(state: &AppState, account_id: &str, item_id: &str, csl: Value, zotero: Option<ZoteroLink>) -> Result<(), ApiError> {
    check_csl(&csl)?;
    let mut key = current_key(state, account_id, item_id).await?;
    if let Some(requested) = CslItem::new(&csl).citation_key().filter(|requested| *requested != key) {
        let mut taken = taken_keys(state, account_id).await?;
        taken.remove(&key);
        key = unique_key(&requested, &mut taken);
    }
    sqlx::query(sql("UPDATE reference_items SET citation_key = $1, csl = $2, updated_at = $3 WHERE id = $4 AND account_id = $5"))
        .bind(&key)
        .bind(without_key(csl).to_string())
        .bind(timestamp_now())
        .bind(item_id)
        .bind(account_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    if let Some(link) = zotero {
        sqlx::query(sql("UPDATE reference_items SET zotero_library = $1, zotero_key = $2, zotero_version = $3 WHERE id = $4 AND account_id = $5"))
            .bind(&link.library)
            .bind(&link.key)
            .bind(link.version)
            .bind(item_id)
            .bind(account_id)
            .execute(&state.db)
            .await
            .map_err(internal_error)?;
    }
    Ok(())
}

pub async fn remove(state: &AppState, account_id: &str, item_ids: &[String]) -> Result<usize, ApiError> {
    let mut removed = 0;
    for item_id in item_ids {
        sqlx::query(sql("DELETE FROM reference_collection_items WHERE item_id = $1"))
            .bind(item_id)
            .execute(&state.db)
            .await
            .map_err(internal_error)?;
        let result = sqlx::query(sql("DELETE FROM reference_items WHERE id = $1 AND account_id = $2"))
            .bind(item_id)
            .bind(account_id)
            .execute(&state.db)
            .await
            .map_err(internal_error)?;
        removed += result.rows_affected() as usize;
    }
    Ok(removed)
}

pub fn with_key(item: &ReferenceItem) -> Value {
    let mut csl = item.csl.clone();
    if let Some(object) = csl.as_object_mut() {
        object.insert("citation-key".to_string(), Value::String(item.citation_key.clone()));
        object.insert("id".to_string(), Value::String(item.id.clone()));
    }
    csl
}

pub async fn items_for_render(state: &AppState, account_id: &str, collection_id: Option<&str>) -> Result<Vec<Value>, ApiError> {
    Ok(list(state, account_id)
        .await?
        .iter()
        .filter(|item| collection_id.map_or(true, |collection| item.collections.iter().any(|id| id == collection)))
        .map(with_key)
        .collect())
}
