use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::accounts::signed_in::ActingAccount;
use crate::db::sql;
use crate::drive::projects::decode_text_blob;
use crate::AppState;

type ApiError = (StatusCode, String);

const MINIMUM_QUERY_LENGTH: usize = 2;
const MAXIMUM_RESULTS: usize = 50;
const SNIPPET_CHARACTERS_BEFORE: usize = 60;
const SNIPPET_CHARACTERS_AFTER: usize = 140;

#[derive(Deserialize)]
pub struct ContentSearchQuery {
    pub q: String,
    pub language: Option<String>,
    pub shared: Option<bool>,
    pub before: Option<String>,
    pub after: Option<String>,
    pub public: Option<bool>,
    pub role: Option<String>,
    pub larger: Option<usize>,
    pub smaller: Option<usize>,
}

impl ContentSearchQuery {
    fn accepts(&self, found: &FoundDocument, user_id: &str) -> bool {
        let FoundDocument { owner_id, language, updated_at, .. } = found;
        let size = found.content.as_ref().map_or(0, Vec::len);
        let document_language = language.as_deref().unwrap_or(crate::compile::latex::TYPST_LANGUAGE);
        let updated_day = updated_at.get(..10).unwrap_or(updated_at.as_str());
        self.language.as_deref().is_none_or(|wanted| wanted == document_language)
            && self.shared.is_none_or(|wanted| wanted == (owner_id != user_id))
            && (self.public != Some(true) || found.public_role.is_some())
            && self.role.as_deref().is_none_or(|role| owner_id != user_id && found.role.as_deref() == Some(role))
            && self.larger.is_none_or(|bytes| size > bytes)
            && self.smaller.is_none_or(|bytes| size < bytes)
            && self.before.as_deref().is_none_or(|day| updated_day < day)
            && self.after.as_deref().is_none_or(|day| updated_day > day)
    }
}

#[derive(Serialize)]
pub struct ContentSearchResult {
    pub id: String,
    pub title: String,
    pub folder_id: Option<String>,
    pub updated_at: String,
    pub language: Option<String>,
    pub shared: bool,
    pub match_count: usize,
    pub snippet: String,
}

#[derive(FromRow)]
struct FoundDocument {
    id: String,
    owner_id: String,
    title: String,
    folder_id: Option<String>,
    updated_at: String,
    language: Option<String>,
    content: Option<Vec<u8>>,
    public_role: Option<String>,
    role: Option<String>,
}

pub async fn search_document_text(
    State(state): State<AppState>,
    Query(query): Query<ContentSearchQuery>,
    ActingAccount(user_id): ActingAccount,
) -> Result<Json<Vec<ContentSearchResult>>, ApiError> {
    let needle = query.q.trim().to_lowercase();
    if needle.chars().count() < MINIMUM_QUERY_LENGTH {
        return Ok(Json(Vec::new()));
    }

    let rows = sqlx::query_as::<_, FoundDocument>(sql(
        "SELECT d.id, d.owner_id, d.title, d.folder_id, d.updated_at, d.language, d.content, d.public_role, \
         (SELECT MAX(r.role) FROM collaborators r WHERE r.document_id = d.id AND r.user_id = $1) AS role FROM documents d \
         WHERE (d.owner_id = $2 OR d.id IN (SELECT c.document_id FROM collaborators c WHERE c.user_id = $3)) \
         AND d.deleted_at IS NULL ORDER BY d.updated_at DESC",
    ))
    .bind(&user_id)
    .bind(&user_id)
    .bind(&user_id)
    .fetch_all(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?
    .into_iter()
    .filter(|found| query.accepts(found, &user_id))
    .collect::<Vec<_>>();

    let results = tokio::task::spawn_blocking(move || find_matches(rows, &needle, &user_id))
        .await
        .map_err(crate::http::server_errors::hidden)?;

    Ok(Json(results))
}

fn find_matches(rows: Vec<FoundDocument>, needle: &str, user_id: &str) -> Vec<ContentSearchResult> {
    let mut results = Vec::new();
    for FoundDocument { id, owner_id, title, folder_id, updated_at, language, content, .. } in rows {
        let text = decode_text_blob(content.as_deref().unwrap_or_default());
        let lowercase_text = text.to_lowercase();
        let Some(first_match) = lowercase_text.find(needle) else {
            continue;
        };

        results.push(ContentSearchResult {
            id,
            title,
            folder_id,
            updated_at,
            language,
            shared: owner_id != user_id,
            match_count: lowercase_text.matches(needle).count(),
            snippet: snippet_around(&text, &lowercase_text, first_match, needle.chars().count()),
        });
        if results.len() >= MAXIMUM_RESULTS {
            break;
        }
    }
    results
}

fn snippet_around(text: &str, lowercase_text: &str, match_byte_index: usize, needle_length: usize) -> String {
    let match_character_index = lowercase_text[..match_byte_index].chars().count();
    let characters: Vec<char> = text.chars().collect();
    let start = match_character_index.saturating_sub(SNIPPET_CHARACTERS_BEFORE);
    let end = (match_character_index + needle_length + SNIPPET_CHARACTERS_AFTER).min(characters.len());
    let start = start.min(end);

    let body: String = characters[start..end].iter().collect();
    let collapsed = body.split_whitespace().collect::<Vec<_>>().join(" ");
    let prefix = if start > 0 { "..." } else { "" };
    let suffix = if end < characters.len() { "..." } else { "" };
    format!("{prefix}{collapsed}{suffix}")
}
