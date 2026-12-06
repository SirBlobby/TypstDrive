use axum::http::StatusCode;
use serde_json::Value;

use crate::citations::ApiError;

fn with_key_from_id(mut item: Value) -> Value {
    if let Some(object) = item.as_object_mut() {
        let id = object.get("id").and_then(Value::as_str).map(str::to_string);
        if let Some(id) = id.filter(|id| !id.contains(char::is_whitespace)) {
            object.entry("citation-key".to_string()).or_insert(Value::String(id));
        }
        object.remove("id");
    }
    item
}

pub fn parse(text: &str) -> Result<Vec<Value>, ApiError> {
    let value: Value = serde_json::from_str(text).map_err(|_| (StatusCode::BAD_REQUEST, "This is not a valid CSL JSON file".to_string()))?;
    let items = match value {
        Value::Array(items) => items,
        Value::Object(_) => vec![value],
        _ => return Err((StatusCode::BAD_REQUEST, "A CSL JSON file holds a list of references".to_string())),
    };
    Ok(items.into_iter().filter(Value::is_object).map(with_key_from_id).collect())
}
