use std::collections::HashMap;

use axum::http::StatusCode;
use serde::{Deserialize, Serialize};

use super::diff::{merged, Incoming, ZoteroReference};
use super::store::{self, NewItem, ZoteroLink};
use super::{collections, parse};
use crate::citations::targets::{clean_file_name, editable_target, read_text};
use crate::citations::zotero::account::require_credentials;
use crate::citations::{zotero, ApiError};
use crate::AppState;

#[derive(Deserialize)]
#[serde(tag = "source", rename_all = "snake_case")]
pub enum ImportSource {
    File { file_name: String, text: String },
    Zotero { library_id: String, collection_key: Option<String> },
    Bibliography { kind: String, item_id: String, file_name: String },
}

pub struct IncomingItems {
    pub items: Vec<Incoming>,
    pub removal_scope: Option<String>,
}

fn plain(csl: Vec<serde_json::Value>) -> Vec<Incoming> {
    csl.into_iter().map(|csl| Incoming { csl, zotero: None }).collect()
}

pub async fn incoming_items(state: &AppState, user_id: &str, source: ImportSource) -> Result<IncomingItems, ApiError> {
    match source {
        ImportSource::File { file_name, text } => Ok(IncomingItems { items: plain(parse::parse_file(&file_name, &text)?), removal_scope: None }),
        ImportSource::Bibliography { kind, item_id, file_name } => {
            let target = editable_target(state, &kind, &item_id, &Some(user_id.to_string())).await?;
            let file_name = clean_file_name(&target, &file_name)?;
            let text = read_text(state, &target, &file_name)
                .await?
                .ok_or((StatusCode::NOT_FOUND, format!("{file_name} was not found")))?;
            Ok(IncomingItems { items: plain(parse::parse_file(&file_name, &text)?), removal_scope: None })
        }
        ImportSource::Zotero { library_id, collection_key } => {
            let account = require_credentials(state, user_id).await?;
            let collection_key = collection_key.filter(|key| !key.trim().is_empty());
            let fetched = zotero::items(&library_id, collection_key.as_deref(), &account.api_key).await?;
            let items = fetched
                .entries
                .into_iter()
                .map(|entry| Incoming {
                    csl: entry.csl,
                    zotero: Some(ZoteroReference { library: library_id.clone(), key: entry.key, version: entry.version }),
                })
                .collect();
            Ok(IncomingItems { items, removal_scope: collection_key.is_none().then_some(library_id) })
        }
    }
}

#[derive(Deserialize)]
pub struct UpdateChoice {
    pub item_id: String,
    pub incoming: Incoming,
}

#[derive(Deserialize)]
pub struct ApplyRequest {
    #[serde(default)]
    pub add: Vec<Incoming>,
    #[serde(default)]
    pub update: Vec<UpdateChoice>,
    #[serde(default)]
    pub remove: Vec<String>,
    pub collection_id: Option<String>,
}

#[derive(Serialize)]
pub struct ApplySummary {
    pub added: usize,
    pub updated: usize,
    pub removed: usize,
}

fn link(zotero: &Option<ZoteroReference>) -> Option<ZoteroLink> {
    zotero.as_ref().map(|zotero| ZoteroLink { library: zotero.library.clone(), key: zotero.key.clone(), version: zotero.version })
}

pub async fn apply(state: &AppState, account_id: &str, user_id: &str, request: ApplyRequest) -> Result<ApplySummary, ApiError> {
    if let Some(collection_id) = &request.collection_id {
        collections::require_owned(state, account_id, collection_id).await?;
    }

    let new_items = request
        .add
        .into_iter()
        .map(|incoming| NewItem {
            source: if incoming.zotero.is_some() { "zotero" } else { "file" },
            zotero: link(&incoming.zotero),
            csl: incoming.csl,
        })
        .collect();
    let mut touched = store::insert_many(state, account_id, user_id, new_items).await?;
    let added = touched.len();

    let existing: HashMap<String, serde_json::Value> = store::list(state, account_id).await?.into_iter().map(|item| (item.id, item.csl)).collect();
    let mut updated = 0;
    for choice in request.update {
        let Some(current) = existing.get(&choice.item_id) else { continue };
        store::update(state, account_id, &choice.item_id, merged(current, &choice.incoming.csl), link(&choice.incoming.zotero)).await?;
        touched.push(choice.item_id);
        updated += 1;
    }

    let removed = store::remove(state, account_id, &request.remove).await?;
    if let Some(collection_id) = &request.collection_id {
        collections::set_membership(state, account_id, collection_id, &touched, true).await?;
    }
    Ok(ApplySummary { added, updated, removed })
}
