pub mod bibtex;
pub mod csl_json;
pub mod latex_text;
pub mod names;
pub mod ris;

use axum::http::StatusCode;
use serde_json::Value;

use crate::citations::ApiError;

pub const MAX_FILE_BYTES: usize = 20 * 1024 * 1024;

pub fn parse_file(file_name: &str, text: &str) -> Result<Vec<Value>, ApiError> {
    if text.len() > MAX_FILE_BYTES {
        return Err((StatusCode::PAYLOAD_TOO_LARGE, "This file is larger than 20 MB".to_string()));
    }
    let lower = file_name.to_ascii_lowercase();
    let items = if lower.ends_with(".bib") || lower.ends_with(".bibtex") {
        bibtex::parse(text)
    } else if lower.ends_with(".ris") || lower.ends_with(".txt") && text.trim_start().starts_with("TY  -") {
        ris::parse(text)
    } else if lower.ends_with(".json") {
        csl_json::parse(text)?
    } else if lower.ends_with(".yml") || lower.ends_with(".yaml") {
        return Err((StatusCode::BAD_REQUEST, "Hayagriva (.yml) files cannot be imported yet. Use a .bib, .ris or CSL .json file.".to_string()));
    } else {
        return Err((StatusCode::BAD_REQUEST, "Import a BibTeX (.bib), RIS (.ris) or CSL JSON (.json) file".to_string()));
    };
    if items.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "No references were found in this file".to_string()));
    }
    Ok(items)
}
