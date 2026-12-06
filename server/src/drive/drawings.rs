use std::collections::{HashMap, HashSet};

use serde_json::{json, Map as JsonMap, Value as Json};
use yrs::types::Value;
use yrs::updates::decoder::Decode;
use yrs::{Any, Doc, Map, ReadTxn, StateVector, Transact, Update};

use crate::realtime::live_documents;
use crate::AppState;

pub const ELEMENTS_MAP: &str = "elements";
pub const FILES_MAP: &str = "files";
pub const FILE_EXTENSION: &str = "excalidraw";

fn json_entries(doc: &Doc, name: &str) -> Vec<(String, Json)> {
    let map = doc.get_or_insert_map(name);
    let transaction = doc.transact();
    map.iter(&transaction)
        .filter_map(|(key, value)| match value {
            Value::Any(Any::String(text)) => serde_json::from_str(&text).ok().map(|parsed| (key.to_string(), parsed)),
            _ => None,
        })
        .collect()
}

fn index_of(element: &Json) -> String {
    element.get("index").and_then(Json::as_str).unwrap_or_default().to_string()
}

pub fn excalidraw_file(content: Option<&[u8]>) -> String {
    let doc = Doc::new();
    if let Some(update) = content.and_then(|bytes| Update::decode_v1(bytes).ok()) {
        doc.transact_mut().apply_update(update);
    }
    let mut elements: Vec<Json> = json_entries(&doc, ELEMENTS_MAP)
        .into_iter()
        .map(|(_, element)| element)
        .filter(|element| !element.get("isDeleted").and_then(Json::as_bool).unwrap_or(false))
        .collect();
    elements.sort_by_key(index_of);
    let files: JsonMap<String, Json> = json_entries(&doc, FILES_MAP).into_iter().collect();
    let file = json!({
        "type": "excalidraw",
        "version": 2,
        "source": "typserif",
        "elements": elements,
        "appState": { "viewBackgroundColor": "#ffffff", "gridSize": null },
        "files": files,
    });
    serde_json::to_string_pretty(&file).unwrap_or_default()
}

fn number(element: &Json, field: &str) -> i64 {
    element.get(field).and_then(Json::as_i64).unwrap_or(0)
}

fn fresh_nonce() -> i64 {
    i64::from(uuid::Uuid::new_v4().as_u128() as u32)
}

fn with_version(mut element: Json, version: i64, deleted: bool) -> String {
    if let Some(object) = element.as_object_mut() {
        object.insert("version".to_string(), json!(version));
        object.insert("versionNonce".to_string(), json!(fresh_nonce()));
        object.insert("isDeleted".to_string(), json!(deleted));
    }
    element.to_string()
}

pub fn apply_snapshot(doc: &Doc, snapshot: &str) -> Result<(), String> {
    let parsed: Json = serde_json::from_str(snapshot).map_err(|_| "This version is not a valid drawing".to_string())?;
    let wanted: Vec<Json> = parsed.get("elements").and_then(Json::as_array).cloned().unwrap_or_default();
    let files: Vec<(String, Json)> = parsed.get("files").and_then(Json::as_object).map(|files| files.clone().into_iter().collect()).unwrap_or_default();
    let current: HashMap<String, Json> = json_entries(doc, ELEMENTS_MAP).into_iter().collect();
    let known_files: HashSet<String> = json_entries(doc, FILES_MAP).into_iter().map(|(id, _)| id).collect();
    let wanted_ids: HashSet<String> = wanted.iter().filter_map(|element| element.get("id").and_then(Json::as_str).map(str::to_string)).collect();

    let elements_map = doc.get_or_insert_map(ELEMENTS_MAP);
    let files_map = doc.get_or_insert_map(FILES_MAP);
    let mut transaction = doc.transact_mut();
    for element in wanted {
        let Some(id) = element.get("id").and_then(Json::as_str).map(str::to_string) else { continue };
        let version = number(&element, "version").max(current.get(&id).map_or(0, |existing| number(existing, "version"))) + 1;
        elements_map.insert(&mut transaction, id.as_str(), with_version(element, version, false));
    }
    for (id, element) in &current {
        let deleted = element.get("isDeleted").and_then(Json::as_bool).unwrap_or(false);
        if !wanted_ids.contains(id) && !deleted {
            elements_map.insert(&mut transaction, id.as_str(), with_version(element.clone(), number(element, "version") + 1, true));
        }
    }
    for (id, file) in files {
        if !known_files.contains(&id) {
            files_map.insert(&mut transaction, id.as_str(), file.to_string());
        }
    }
    Ok(())
}

async fn stored_state(state: &AppState, document_id: &str) -> Option<Vec<u8>> {
    crate::drive::documents::stored_content(state, document_id).await
}

pub async fn current_state(state: &AppState, document_id: &str) -> Option<Vec<u8>> {
    let room_id = live_documents::document_room(document_id);
    if let Some(awareness) = live_documents::room(state, &room_id).await {
        let awareness = awareness.read().await;
        return Some(awareness.doc().transact().encode_state_as_update_v1(&StateVector::default()));
    }
    stored_state(state, document_id).await
}

pub async fn current_file(state: &AppState, document_id: &str) -> Option<String> {
    Some(excalidraw_file(current_state(state, document_id).await.as_deref()))
}

pub async fn restore(state: &AppState, document_id: &str, snapshot: &str) -> Result<Vec<u8>, String> {
    let room_id = live_documents::document_room(document_id);
    if let Some(awareness) = live_documents::room(state, &room_id).await {
        let (update, full_state) = {
            let awareness = awareness.read().await;
            let doc = awareness.doc();
            let before = doc.transact().state_vector();
            apply_snapshot(doc, snapshot)?;
            let transaction = doc.transact();
            (transaction.encode_diff_v1(&before), transaction.encode_state_as_update_v1(&StateVector::default()))
        };
        crate::realtime::relay::publish_update(state, &room_id, update);
        return Ok(full_state);
    }
    let doc = Doc::new();
    if let Some(update) = stored_state(state, document_id).await.and_then(|bytes| Update::decode_v1(&bytes).ok()) {
        doc.transact_mut().apply_update(update);
    }
    apply_snapshot(&doc, snapshot)?;
    let full_state = doc.transact().encode_state_as_update_v1(&StateVector::default());
    Ok(full_state)
}

#[cfg(test)]
mod tests {
    use yrs::{Doc, Map, ReadTxn, StateVector, Transact};

    use super::{excalidraw_file, ELEMENTS_MAP};

    #[test]
    fn writes_live_elements_in_order() {
        let doc = Doc::new();
        let elements = doc.get_or_insert_map(ELEMENTS_MAP);
        {
            let mut transaction = doc.transact_mut();
            elements.insert(&mut transaction, "b", r#"{"id":"b","index":"a1","type":"rectangle"}"#);
            elements.insert(&mut transaction, "a", r#"{"id":"a","index":"a0","type":"ellipse"}"#);
            elements.insert(&mut transaction, "c", r#"{"id":"c","index":"a2","isDeleted":true}"#);
        }
        let content = doc.transact().encode_state_as_update_v1(&StateVector::default());
        let file: serde_json::Value = serde_json::from_str(&excalidraw_file(Some(&content))).unwrap();
        let ids: Vec<&str> = file["elements"].as_array().unwrap().iter().map(|element| element["id"].as_str().unwrap()).collect();
        assert_eq!(ids, vec!["a", "b"]);
        assert_eq!(file["type"], "excalidraw");
    }

    #[test]
    fn restoring_brings_back_old_shapes_with_higher_versions() {
        let doc = Doc::new();
        let elements = doc.get_or_insert_map(ELEMENTS_MAP);
        {
            let mut transaction = doc.transact_mut();
            elements.insert(&mut transaction, "a", r#"{"id":"a","index":"a0","version":5,"x":10}"#);
            elements.insert(&mut transaction, "new", r#"{"id":"new","index":"a1","version":1}"#);
        }
        let snapshot = r#"{"elements":[{"id":"a","index":"a0","version":2,"x":0}],"files":{}}"#;
        super::apply_snapshot(&doc, snapshot).unwrap();
        let content = doc.transact().encode_state_as_update_v1(&StateVector::default());
        let file: serde_json::Value = serde_json::from_str(&excalidraw_file(Some(&content))).unwrap();
        let shapes = file["elements"].as_array().unwrap();
        assert_eq!(shapes.len(), 1);
        assert_eq!(shapes[0]["x"], 0);
        assert_eq!(shapes[0]["version"], 6);
    }
}
