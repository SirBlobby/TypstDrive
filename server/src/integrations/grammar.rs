use std::sync::OnceLock;
use std::time::Duration;

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::accounts::signed_in::SignedInUser;
use crate::AppState;

type ApiError = (StatusCode, String);

const MAX_TEXT_CHARACTERS: usize = 40_000;
const MAX_REPLACEMENTS: usize = 5;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);
const LANGUAGE_PATTERN_MAX: usize = 12;

fn server_url() -> Option<&'static str> {
    static URL: OnceLock<Option<String>> = OnceLock::new();
    URL.get_or_init(|| {
        std::env::var("LANGUAGETOOL_URL")
            .ok()
            .map(|value| value.trim().trim_end_matches('/').to_string())
            .filter(|value| !value.is_empty())
    })
    .as_deref()
}

#[derive(Deserialize)]
pub struct Segment {
    text: Option<String>,
    markup: Option<String>,
}

#[derive(Deserialize)]
pub struct CheckRequest {
    segments: Vec<Segment>,
    language: String,
}

#[derive(Serialize)]
pub struct GrammarMatch {
    offset: usize,
    length: usize,
    message: String,
    short_message: String,
    replacements: Vec<String>,
    rule_id: String,
    category: String,
}

#[derive(Serialize)]
pub struct GrammarStatus {
    available: bool,
}

pub async fn status() -> Json<GrammarStatus> {
    Json(GrammarStatus { available: server_url().is_some() })
}

fn clean_language(language: &str) -> String {
    let valid = !language.is_empty()
        && language.len() <= LANGUAGE_PATTERN_MAX
        && language.chars().all(|character| character.is_ascii_alphanumeric() || character == '-');
    if valid { language.to_string() } else { "auto".to_string() }
}

fn annotation(segments: &[Segment]) -> Result<Value, ApiError> {
    let mut characters = 0;
    let mut parts = Vec::with_capacity(segments.len());
    for segment in segments {
        let (key, value) = match (&segment.text, &segment.markup) {
            (Some(text), None) => ("text", text),
            (None, Some(markup)) => ("markup", markup),
            _ => return Err((StatusCode::BAD_REQUEST, "Each part needs either text or markup".to_string())),
        };
        characters += value.chars().count();
        parts.push(json!({ key: value }));
    }
    if characters > MAX_TEXT_CHARACTERS {
        return Err((StatusCode::PAYLOAD_TOO_LARGE, format!("Grammar checking handles up to {MAX_TEXT_CHARACTERS} characters at a time")));
    }
    Ok(json!({ "annotation": parts }))
}

fn read_match(entry: &Value) -> Option<GrammarMatch> {
    Some(GrammarMatch {
        offset: entry.get("offset")?.as_u64()? as usize,
        length: entry.get("length")?.as_u64()? as usize,
        message: entry.get("message")?.as_str()?.to_string(),
        short_message: entry.get("shortMessage").and_then(Value::as_str).unwrap_or_default().to_string(),
        replacements: entry
            .get("replacements")
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(|item| item.get("value")?.as_str().map(str::to_string)).take(MAX_REPLACEMENTS).collect())
            .unwrap_or_default(),
        rule_id: entry.pointer("/rule/id").and_then(Value::as_str).unwrap_or_default().to_string(),
        category: entry.pointer("/rule/category/name").and_then(Value::as_str).unwrap_or_default().to_string(),
    })
}

fn ask_languagetool(url: String, data: String, language: String) -> Result<Vec<GrammarMatch>, String> {
    let agent = ureq::AgentBuilder::new().timeout(REQUEST_TIMEOUT).user_agent("Typserif").build();
    let response = agent
        .post(&format!("{url}/v2/check"))
        .set("Accept", "application/json")
        .send_form(&[("data", data.as_str()), ("language", language.as_str())])
        .map_err(|error| error.to_string())?;
    let body: Value = serde_json::from_str(&response.into_string().map_err(|error| error.to_string())?).map_err(|error| error.to_string())?;
    Ok(body.get("matches").and_then(Value::as_array).map(|matches| matches.iter().filter_map(read_match).collect()).unwrap_or_default())
}

pub async fn check(State(_state): State<AppState>, _user: SignedInUser, Json(request): Json<CheckRequest>) -> Result<Json<Vec<GrammarMatch>>, ApiError> {
    let Some(url) = server_url() else {
        return Err((StatusCode::NOT_FOUND, "Grammar checking is not set up on this server".to_string()));
    };
    let data = annotation(&request.segments)?.to_string();
    let language = clean_language(&request.language);
    let url = url.to_string();
    let matches = tokio::task::spawn_blocking(move || ask_languagetool(url, data, language))
        .await
        .map_err(crate::http::server_errors::hidden)?
        .map_err(|error| {
            tracing::warn!("LanguageTool check failed: {error}");
            (StatusCode::BAD_GATEWAY, "The grammar checker is not reachable right now".to_string())
        })?;
    Ok(Json(matches))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_odd_language_codes() {
        assert_eq!(clean_language("en-US"), "en-US");
        assert_eq!(clean_language("en&US"), "auto");
        assert_eq!(clean_language(""), "auto");
    }
}
