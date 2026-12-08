use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::accounts::client_info::ClientInfo;
use crate::accounts::signed_in::SignedInUser;
use crate::db::sql;
use crate::security::hashing::sha256_hex;
use crate::AppState;

type ApiError = (StatusCode, String);

const PASSWORD_LENGTH: usize = 24;
const MAX_PER_USER: i64 = 20;
const LOGIN_SCOPE: &str = "webdav";

#[derive(Serialize, FromRow)]
pub struct AppPasswordView {
    id: String,
    name: String,
    created_at: String,
    last_used_at: Option<String>,
}

#[derive(Deserialize)]
pub struct NewAppPassword {
    name: String,
}

#[derive(Serialize)]
pub struct CreatedAppPassword {
    password: String,
}

fn internal_error(error: impl ToString) -> ApiError {
    crate::http::server_errors::hidden(error)
}

pub async fn list(State(state): State<AppState>, SignedInUser(user_id): SignedInUser) -> Result<Json<Vec<AppPasswordView>>, ApiError> {
    sqlx::query_as::<_, AppPasswordView>(sql("SELECT id, name, created_at, last_used_at FROM app_passwords WHERE user_id = $1 ORDER BY created_at"))
        .bind(&user_id)
        .fetch_all(&state.db)
        .await
        .map(Json)
        .map_err(internal_error)
}

pub async fn create(State(state): State<AppState>, SignedInUser(user_id): SignedInUser, Json(request): Json<NewAppPassword>) -> Result<Json<CreatedAppPassword>, ApiError> {
    let name = request.name.trim();
    if name.is_empty() || name.chars().count() > 60 {
        return Err((StatusCode::BAD_REQUEST, "Names are 1 to 60 characters".to_string()));
    }
    let (count,) = sqlx::query_as::<_, (i64,)>(sql("SELECT CAST(COUNT(*) AS BIGINT) FROM app_passwords WHERE user_id = $1"))
        .bind(&user_id)
        .fetch_one(&state.db)
        .await
        .map_err(internal_error)?;
    if count >= MAX_PER_USER {
        return Err((StatusCode::BAD_REQUEST, format!("You can have up to {MAX_PER_USER} app passwords")));
    }
    let password = crate::accounts::random_text::random_text(PASSWORD_LENGTH);
    sqlx::query(sql("INSERT INTO app_passwords (id, user_id, name, password_hash, created_at) VALUES ($1, $2, $3, $4, $5)"))
        .bind(Uuid::new_v4().to_string())
        .bind(&user_id)
        .bind(name)
        .bind(sha256_hex(password.as_bytes()))
        .bind(crate::db::timestamp_now())
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(Json(CreatedAppPassword { password }))
}

pub async fn revoke(State(state): State<AppState>, SignedInUser(user_id): SignedInUser, Path(id): Path<String>) -> Result<StatusCode, ApiError> {
    sqlx::query(sql("DELETE FROM app_passwords WHERE id = $1 AND user_id = $2"))
        .bind(&id)
        .bind(&user_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

fn basic_credentials(headers: &HeaderMap) -> Option<(String, String)> {
    use base64::Engine as _;
    let value = headers.get(axum::http::header::AUTHORIZATION)?.to_str().ok()?;
    let encoded = value.strip_prefix("Basic ").or_else(|| value.strip_prefix("basic "))?;
    let decoded = String::from_utf8(base64::engine::general_purpose::STANDARD.decode(encoded.trim()).ok()?).ok()?;
    let (login, password) = decoded.split_once(':')?;
    Some((login.trim().to_string(), password.to_string()))
}

async fn user_for_login(state: &AppState, login: &str) -> Option<String> {
    if let Ok(Some(user)) = crate::accounts::lookup::user_by_email(state, login).await {
        return Some(user.id);
    }
    sqlx::query_as::<_, (String,)>(sql("SELECT id FROM users WHERE LOWER(username) = LOWER($1) AND account_kind = 'user'"))
        .bind(login)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten()
        .map(|(id,)| id)
}

pub async fn authenticate(state: &AppState, headers: &HeaderMap, client: &ClientInfo) -> Result<String, ApiError> {
    let unauthorized = || (StatusCode::UNAUTHORIZED, "Sign in with your email and an app password".to_string());
    let (login, password) = basic_credentials(headers).ok_or_else(unauthorized)?;
    state.login_guard.ensure_allowed(LOGIN_SCOPE, &login, &client.ip_address)?;
    let hash = sha256_hex(password.as_bytes());
    let matched = match user_for_login(state, &login).await {
        Some(user_id) => sqlx::query_as::<_, (String,)>(sql("SELECT id FROM app_passwords WHERE user_id = $1 AND password_hash = $2"))
            .bind(&user_id)
            .bind(&hash)
            .fetch_optional(&state.db)
            .await
            .ok()
            .flatten()
            .map(|(password_id,)| (user_id, password_id)),
        None => None,
    };
    let Some((user_id, password_id)) = matched else {
        let rules = crate::accounts::auth_settings::load(state).await.lockout_rules();
        state.login_guard.record_failure(LOGIN_SCOPE, &login, &client.ip_address, rules);
        return Err(unauthorized());
    };
    state.login_guard.record_success(LOGIN_SCOPE, &login);
    let _ = sqlx::query(sql("UPDATE app_passwords SET last_used_at = $1 WHERE id = $2"))
        .bind(crate::db::timestamp_now())
        .bind(&password_id)
        .execute(&state.db)
        .await;
    Ok(user_id)
}
