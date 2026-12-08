use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::store::ReferenceItem;
use crate::citations::csl::{base_key, CslItem};

const COMPARED_FIELDS: &[(&str, &str)] = &[
    ("type", "Type"),
    ("title", "Title"),
    ("author", "Authors"),
    ("editor", "Editors"),
    ("issued", "Date"),
    ("container-title", "Published in"),
    ("volume", "Volume"),
    ("issue", "Issue"),
    ("page", "Pages"),
    ("publisher", "Publisher"),
    ("publisher-place", "Place"),
    ("edition", "Edition"),
    ("DOI", "DOI"),
    ("URL", "URL"),
    ("ISBN", "ISBN"),
    ("ISSN", "ISSN"),
    ("abstract", "Abstract"),
    ("note", "Note"),
];

#[derive(Serialize, Deserialize, Clone)]
pub struct ZoteroReference {
    pub library: String,
    pub key: String,
    pub version: i64,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Incoming {
    pub csl: Value,
    pub zotero: Option<ZoteroReference>,
}

#[derive(Serialize)]
pub struct FieldChange {
    pub field: &'static str,
    pub label: &'static str,
    pub library: String,
    pub incoming: String,
}

#[derive(Serialize)]
pub struct DiffEntry {
    pub status: &'static str,
    pub title: String,
    pub citation_key: String,
    pub item_id: Option<String>,
    pub changes: Vec<FieldChange>,
    pub incoming: Incoming,
}

#[derive(Serialize)]
pub struct RemovedEntry {
    pub item_id: String,
    pub title: String,
    pub citation_key: String,
}

#[derive(Serialize)]
pub struct Diff {
    pub entries: Vec<DiffEntry>,
    pub removed: Vec<RemovedEntry>,
}

fn people_text(value: &Value) -> String {
    value
        .as_array()
        .map(|people| {
            people
                .iter()
                .map(|person| {
                    let family = person.get("family").and_then(Value::as_str).unwrap_or_default();
                    let given = person.get("given").and_then(Value::as_str).unwrap_or_default();
                    let literal = person.get("literal").and_then(Value::as_str).unwrap_or_default();
                    if !literal.is_empty() {
                        literal.to_string()
                    } else if given.is_empty() {
                        family.to_string()
                    } else {
                        format!("{family}, {given}")
                    }
                })
                .collect::<Vec<_>>()
                .join("; ")
        })
        .unwrap_or_default()
}

fn date_text(value: &Value) -> String {
    let Some(parts) = value.pointer("/date-parts/0").and_then(Value::as_array) else {
        return value.get("raw").and_then(Value::as_str).unwrap_or_default().to_string();
    };
    parts
        .iter()
        .map(|part| match part {
            Value::Number(number) => number.to_string(),
            Value::String(text) => text.clone(),
            _ => String::new(),
        })
        .collect::<Vec<_>>()
        .join("-")
}

pub fn field_text(csl: &Value, field: &str) -> String {
    let Some(value) = csl.get(field) else { return String::new() };
    let text = match field {
        "author" | "editor" => people_text(value),
        "issued" => date_text(value),
        _ => match value {
            Value::String(text) => text.clone(),
            Value::Number(number) => number.to_string(),
            _ => String::new(),
        },
    };
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn normalized(text: &str) -> String {
    text.chars().filter(|character| character.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

fn title_and_year(csl: &Value) -> Option<String> {
    let title = normalized(&field_text(csl, "title"));
    (!title.is_empty()).then(|| format!("{title}:{}", field_text(csl, "issued").split('-').next().unwrap_or_default()))
}

fn doi(csl: &Value) -> Option<String> {
    let doi = field_text(csl, "DOI").to_lowercase();
    let doi = doi.trim_start_matches("https://doi.org/").trim_start_matches("http://dx.doi.org/").to_string();
    (!doi.is_empty()).then_some(doi)
}

fn find_match<'a>(library: &'a [ReferenceItem], used: &HashSet<String>, incoming: &Incoming) -> Option<&'a ReferenceItem> {
    let available = || library.iter().filter(move |item| !used.contains(&item.id));
    if let Some(zotero) = &incoming.zotero {
        let found = available().find(|item| item.zotero_library.as_deref() == Some(zotero.library.as_str()) && item.zotero_key.as_deref() == Some(zotero.key.as_str()));
        if found.is_some() {
            return found;
        }
    }
    if let Some(doi) = doi(&incoming.csl) {
        if let Some(found) = available().find(|item| self::doi(&item.csl).as_deref() == Some(doi.as_str())) {
            return Some(found);
        }
    }
    if let Some(key) = CslItem::new(&incoming.csl).citation_key() {
        if let Some(found) = available().find(|item| item.citation_key == key) {
            return Some(found);
        }
    }
    let wanted = title_and_year(&incoming.csl)?;
    available().find(|item| title_and_year(&item.csl).as_deref() == Some(wanted.as_str()))
}

fn changes(library: &Value, incoming: &Value) -> Vec<FieldChange> {
    COMPARED_FIELDS
        .iter()
        .filter_map(|(field, label)| {
            let new_text = field_text(incoming, field);
            let old_text = field_text(library, field);
            (!new_text.is_empty() && new_text != old_text).then_some(FieldChange { field, label, library: old_text, incoming: new_text })
        })
        .collect()
}

pub fn diff(library: &[ReferenceItem], incoming: Vec<Incoming>, removed_from_zotero_library: Option<&str>) -> Diff {
    let mut used = HashSet::new();
    let mut entries = Vec::with_capacity(incoming.len());
    for item in incoming {
        let title = CslItem::new(&item.csl).text("title").unwrap_or_else(|| "Untitled".to_string());
        let entry = match find_match(library, &used, &item) {
            Some(existing) => {
                used.insert(existing.id.clone());
                let changes = changes(&existing.csl, &item.csl);
                let zotero_moved = item.zotero.as_ref().is_some_and(|zotero| existing.zotero_version != Some(zotero.version)) && changes.is_empty();
                DiffEntry {
                    status: if changes.is_empty() && !zotero_moved { "unchanged" } else { "changed" },
                    title,
                    citation_key: existing.citation_key.clone(),
                    item_id: Some(existing.id.clone()),
                    changes,
                    incoming: item,
                }
            }
            None => DiffEntry { status: "new", title, citation_key: base_key(&CslItem::new(&item.csl)), item_id: None, changes: Vec::new(), incoming: item },
        };
        entries.push(entry);
    }

    let removed = match removed_from_zotero_library {
        Some(zotero_library) => library
            .iter()
            .filter(|item| item.zotero_library.as_deref() == Some(zotero_library) && !used.contains(&item.id))
            .map(|item| RemovedEntry {
                item_id: item.id.clone(),
                title: CslItem::new(&item.csl).text("title").unwrap_or_else(|| "Untitled".to_string()),
                citation_key: item.citation_key.clone(),
            })
            .collect(),
        None => Vec::new(),
    };
    Diff { entries, removed }
}

pub fn merged(existing: &Value, incoming: &Value) -> Value {
    let mut merged = existing.clone();
    if let (Some(target), Some(source)) = (merged.as_object_mut(), incoming.as_object()) {
        for (field, value) in source {
            if field != "id" {
                target.insert(field.clone(), value.clone());
            }
        }
    }
    merged
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{diff, Incoming, ZoteroReference};
    use crate::citations::library::store::ReferenceItem;

    fn stored(id: &str, key: &str, csl: serde_json::Value, zotero_key: Option<&str>) -> ReferenceItem {
        ReferenceItem {
            id: id.to_string(),
            citation_key: key.to_string(),
            csl,
            source: "manual".to_string(),
            zotero_library: zotero_key.map(|_| "users/1".to_string()),
            zotero_key: zotero_key.map(str::to_string),
            zotero_version: zotero_key.map(|_| 3),
            collections: Vec::new(),
            updated_at: None,
        }
    }

    fn incoming(csl: serde_json::Value, zotero_key: Option<&str>, version: i64) -> Incoming {
        Incoming { csl, zotero: zotero_key.map(|key| ZoteroReference { library: "users/1".to_string(), key: key.to_string(), version }) }
    }

    #[test]
    fn finds_new_changed_unchanged_and_removed_items() {
        let library = vec![
            stored("a", "lecun2015", json!({ "title": "Deep learning", "DOI": "10.1038/nature14539", "volume": "521" }), None),
            stored("b", "smith2020", json!({ "title": "Old title" }), Some("Z1")),
            stored("c", "gone2019", json!({ "title": "Removed in Zotero" }), Some("Z9")),
            stored("d", "same2021", json!({ "title": "Same paper", "issued": { "date-parts": [[2021]] } }), None),
        ];
        let result = diff(
            &library,
            vec![
                incoming(json!({ "title": "Deep Learning", "DOI": "https://doi.org/10.1038/NATURE14539", "volume": "521" }), None, 0),
                incoming(json!({ "title": "New title" }), Some("Z1"), 4),
                incoming(json!({ "title": "Same paper", "issued": { "date-parts": [[2021]] } }), None, 0),
                incoming(json!({ "title": "Brand new" }), None, 0),
            ],
            Some("users/1"),
        );
        let statuses: Vec<&str> = result.entries.iter().map(|entry| entry.status).collect();
        assert_eq!(statuses, vec!["changed", "changed", "unchanged", "new"]);
        assert_eq!(result.entries[0].item_id.as_deref(), Some("a"));
        assert_eq!(result.entries[0].changes[0].field, "title");
        assert_eq!(result.entries[1].changes[0].incoming, "New title");
        assert_eq!(result.removed.len(), 1);
        assert_eq!(result.removed[0].item_id, "c");
    }
}
