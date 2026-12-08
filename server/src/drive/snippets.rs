use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::accounts::signed_in::SignedInUser;
use crate::db::sql;
use crate::teams::membership;
use crate::AppState;

type ApiError = (StatusCode, String);

const MAX_NAME_LENGTH: usize = 60;
const MAX_SHORTCUT_LENGTH: usize = 30;
const MAX_BODY_LENGTH: usize = 20_000;
const MAX_PER_ACCOUNT: i64 = 300;
const LANGUAGES: [&str; 3] = ["any", "typst", "latex"];

#[derive(FromRow)]
struct SnippetRow {
    id: String,
    account_id: String,
    name: String,
    shortcut: String,
    body: String,
    language: String,
}

#[derive(Serialize)]
pub struct SnippetView {
    id: String,
    account_id: String,
    owner_name: Option<String>,
    name: String,
    shortcut: String,
    body: String,
    language: String,
    can_edit: bool,
}

#[derive(Deserialize)]
pub struct SnippetRequest {
    account_id: Option<String>,
    name: String,
    shortcut: String,
    body: String,
    language: String,
}

fn internal_error(error: impl ToString) -> ApiError {
    crate::http::server_errors::hidden(error)
}

fn bad_request(message: impl Into<String>) -> ApiError {
    (StatusCode::BAD_REQUEST, message.into())
}

struct CleanSnippet {
    name: String,
    shortcut: String,
    body: String,
    language: String,
}

fn clean(request: &SnippetRequest) -> Result<CleanSnippet, ApiError> {
    let name = request.name.trim().to_string();
    let shortcut = request.shortcut.trim().to_lowercase();
    if name.is_empty() || name.chars().count() > MAX_NAME_LENGTH {
        return Err(bad_request(format!("Names are 1 to {MAX_NAME_LENGTH} characters")));
    }
    let shortcut_is_valid = !shortcut.is_empty()
        && shortcut.chars().count() <= MAX_SHORTCUT_LENGTH
        && shortcut.chars().all(|character| character.is_ascii_alphanumeric() || character == '-' || character == '_');
    if !shortcut_is_valid {
        return Err(bad_request(format!("Shortcuts are 1 to {MAX_SHORTCUT_LENGTH} letters, digits, - or _")));
    }
    if request.body.trim().is_empty() || request.body.len() > MAX_BODY_LENGTH {
        return Err(bad_request("The snippet text is empty or too long"));
    }
    if !LANGUAGES.contains(&request.language.as_str()) {
        return Err(bad_request("Language must be any, typst or latex"));
    }
    Ok(CleanSnippet { name, shortcut, body: request.body.clone(), language: request.language.clone() })
}

async fn can_edit_account(state: &AppState, account_id: &str, user_id: &str) -> bool {
    account_id == user_id || membership(state, account_id, user_id).await.is_some_and(|role| role.can_change_content())
}

async fn team_names(state: &AppState, user_id: &str) -> Result<Vec<(String, String)>, ApiError> {
    sqlx::query_as::<_, (String, String)>(sql(
        "SELECT teams.id, teams.name FROM teams INNER JOIN team_members ON team_members.team_id = teams.id WHERE team_members.user_id = $1",
    ))
    .bind(user_id)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)
}

async fn rows_for(state: &AppState, account_id: &str) -> Result<Vec<SnippetRow>, ApiError> {
    sqlx::query_as::<_, SnippetRow>(sql(
        "SELECT id, account_id, name, shortcut, body, language FROM snippets WHERE account_id = $1 ORDER BY LOWER(name)",
    ))
    .bind(account_id)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)
}

pub async fn list_snippets(State(state): State<AppState>, SignedInUser(user_id): SignedInUser) -> Result<Json<Vec<SnippetView>>, ApiError> {
    let mut accounts = vec![(user_id.clone(), None)];
    accounts.extend(team_names(&state, &user_id).await?.into_iter().map(|(id, name)| (id, Some(name))));

    let mut snippets = Vec::new();
    for (account_id, owner_name) in accounts {
        let can_edit = can_edit_account(&state, &account_id, &user_id).await;
        for row in rows_for(&state, &account_id).await? {
            snippets.push(SnippetView {
                id: row.id,
                account_id: row.account_id,
                owner_name: owner_name.clone(),
                name: row.name,
                shortcut: row.shortcut,
                body: row.body,
                language: row.language,
                can_edit,
            });
        }
    }
    Ok(Json(snippets))
}

async fn owning_account(state: &AppState, snippet_id: &str) -> Result<String, ApiError> {
    sqlx::query_as::<_, (String,)>(sql("SELECT account_id FROM snippets WHERE id = $1"))
        .bind(snippet_id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?
        .map(|(account_id,)| account_id)
        .ok_or((StatusCode::NOT_FOUND, "Snippet not found".to_string()))
}

pub async fn create_snippet(
    State(state): State<AppState>,
    SignedInUser(user_id): SignedInUser,
    Json(request): Json<SnippetRequest>,
) -> Result<StatusCode, ApiError> {
    let snippet = clean(&request)?;
    let account_id = request.account_id.clone().filter(|id| !id.is_empty()).unwrap_or_else(|| user_id.clone());
    if !can_edit_account(&state, &account_id, &user_id).await {
        return Err((StatusCode::FORBIDDEN, "You cannot add snippets there".to_string()));
    }
    let (count,) = sqlx::query_as::<_, (i64,)>(sql("SELECT CAST(COUNT(*) AS BIGINT) FROM snippets WHERE account_id = $1"))
        .bind(&account_id)
        .fetch_one(&state.db)
        .await
        .map_err(internal_error)?;
    if count >= MAX_PER_ACCOUNT {
        return Err(bad_request(format!("There can be up to {MAX_PER_ACCOUNT} snippets")));
    }
    sqlx::query(sql(
        "INSERT INTO snippets (id, account_id, name, shortcut, body, language, created_by, updated_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    ))
    .bind(Uuid::new_v4().to_string())
    .bind(&account_id)
    .bind(&snippet.name)
    .bind(&snippet.shortcut)
    .bind(&snippet.body)
    .bind(&snippet.language)
    .bind(&user_id)
    .bind(crate::db::timestamp_now())
    .execute(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(StatusCode::CREATED)
}

pub async fn update_snippet(
    State(state): State<AppState>,
    SignedInUser(user_id): SignedInUser,
    Path(snippet_id): Path<String>,
    Json(request): Json<SnippetRequest>,
) -> Result<StatusCode, ApiError> {
    let snippet = clean(&request)?;
    let account_id = owning_account(&state, &snippet_id).await?;
    if !can_edit_account(&state, &account_id, &user_id).await {
        return Err((StatusCode::FORBIDDEN, "You cannot change this snippet".to_string()));
    }
    sqlx::query(sql("UPDATE snippets SET name = $1, shortcut = $2, body = $3, language = $4, updated_at = $5 WHERE id = $6"))
        .bind(&snippet.name)
        .bind(&snippet.shortcut)
        .bind(&snippet.body)
        .bind(&snippet.language)
        .bind(crate::db::timestamp_now())
        .bind(&snippet_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_snippet(State(state): State<AppState>, SignedInUser(user_id): SignedInUser, Path(snippet_id): Path<String>) -> Result<StatusCode, ApiError> {
    let account_id = owning_account(&state, &snippet_id).await?;
    if !can_edit_account(&state, &account_id, &user_id).await {
        return Err((StatusCode::FORBIDDEN, "You cannot delete this snippet".to_string()));
    }
    sqlx::query(sql("DELETE FROM snippets WHERE id = $1"))
        .bind(&snippet_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}
