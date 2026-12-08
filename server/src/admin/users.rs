use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use axum_extra::extract::cookie::SignedCookieJar;
use serde::Serialize;
use uuid::Uuid;

use crate::{
    accounts::client_info::ClientInfo,
    admin::audit,
    admin::models::{AdminCreateUserRequest, AdminUserView, UpdateUserRequest},
    AppState,
};
use crate::db::sql;
use crate::file_storage::cleanup::{remove_unused, stored_keys, FileHolder};

pub(crate) async fn require_admin(state: &AppState, jar: &SignedCookieJar) -> Result<String, (StatusCode, String)> {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;

    let is_admin: Option<(i64,)> = sqlx::query_as(sql("SELECT is_admin FROM users WHERE id = $1"))
        .bind(&user_id)
        .fetch_optional(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?;

    match is_admin {
        Some((v,)) if v != 0 => Ok(user_id),
        _ => Err((StatusCode::FORBIDDEN, "Admin access required".to_string())),
    }
}

pub(crate) async fn require_secure_admin(state: &AppState, jar: &SignedCookieJar) -> Result<String, (StatusCode, String)> {
    let admin_id = require_admin(state, jar).await?;
    match crate::accounts::two_factor::method_of(state, &admin_id).await {
        Some(_) => Ok(admin_id),
        None => Err((
            StatusCode::FORBIDDEN,
            "Turn on two-factor authentication in your account settings before managing users".to_string(),
        )),
    }
}

async fn find_user(state: &AppState, user_id: &str) -> Result<Option<AdminUserView>, sqlx::Error> {
    sqlx::query_as::<_, AdminUserView>(sql(
        "SELECT u.id, u.username, u.email, u.is_admin, u.email_verified, u.created_at, u.two_factor_method, u.password_change_required, a.updated_at AS avatar_updated_at FROM users u LEFT JOIN user_avatars a ON a.user_id = u.id \
         WHERE u.id = $1 AND u.account_kind = 'user'",
    ))
    .bind(user_id)
    .fetch_optional(&state.db)
    .await
}

fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

#[derive(Serialize)]
pub struct CreatedUser {
    #[serde(flatten)]
    user: AdminUserView,
    temporary_password: String,
    temporary_password_expires_at: String,
}

pub async fn create_user(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    client: ClientInfo,
    Json(payload): Json<AdminCreateUserRequest>,
) -> Result<(StatusCode, Json<CreatedUser>), (StatusCode, String)> {
    let admin_id = require_secure_admin(&state, &jar).await?;

    if payload.username.is_empty() || payload.email.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Username and email are required".to_string()));
    }
    crate::accounts::usernames::check_available(&state, &payload.username, "").await?;

    let user_id = Uuid::new_v4().to_string();
    let is_admin = payload.is_admin.unwrap_or(false);

    let inserted = sqlx::query(sql("INSERT INTO users (id, username, email, password_hash, is_admin, email_verified) VALUES ($1, $2, $3, $4, $5, $6)"))
        .bind(&user_id)
        .bind(&payload.username)
        .bind(payload.email.trim())
        .bind(crate::accounts::passwords::NO_PASSWORD)
        .bind(if is_admin { 1i64 } else { 0i64 })
        .bind(1i64)
        .execute(&state.db)
        .await;

    match inserted {
        Ok(_) => {}
        Err(sqlx::Error::Database(err)) if err.is_unique_violation() => {
            return Err((StatusCode::CONFLICT, "Username or email already exists".to_string()));
        }
        Err(err) => return Err(crate::http::server_errors::hidden(err)),
    }

    let temporary = crate::accounts::passwords::temporary::assign(&state, &user_id).await?;
    let user = find_user(&state, &user_id)
        .await
        .map_err(crate::http::server_errors::hidden)?
        .ok_or((StatusCode::NOT_FOUND, "User not found".to_string()))?;

    let details = format!("email {}, admin {}", user.email, yes_no(is_admin));
    audit::record(&state, &admin_id, &client, "user.create", &user.username, &details).await;
    Ok((
        StatusCode::CREATED,
        Json(CreatedUser { user, temporary_password: temporary.password, temporary_password_expires_at: temporary.expires_at }),
    ))
}

pub async fn list_users(
    State(state): State<AppState>,
    jar: SignedCookieJar,
) -> Result<Json<Vec<AdminUserView>>, (StatusCode, String)> {
    require_admin(&state, &jar).await?;

    let users = sqlx::query_as::<_, AdminUserView>(
        sql(
            "SELECT u.id, u.username, u.email, u.is_admin, u.email_verified, u.created_at, u.two_factor_method, u.password_change_required, a.updated_at AS avatar_updated_at FROM users u LEFT JOIN user_avatars a ON a.user_id = u.id \
             WHERE u.account_kind = 'user' ORDER BY u.created_at ASC",
        )
    )
    .fetch_all(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    Ok(Json(users))
}

pub async fn update_user(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    client: ClientInfo,
    Path(user_id): Path<String>,
    Json(payload): Json<UpdateUserRequest>,
) -> Result<Json<AdminUserView>, (StatusCode, String)> {
    let requester_id = require_secure_admin(&state, &jar).await?;
    let internal = |e: sqlx::Error| crate::http::server_errors::hidden(e);

    let existing = find_user(&state, &user_id)
        .await
        .map_err(internal)?
        .ok_or((StatusCode::NOT_FOUND, "User not found".to_string()))?;

    if let Some(is_admin) = payload.is_admin {
        if !is_admin && requester_id == user_id {
            return Err((StatusCode::BAD_REQUEST, "Cannot remove your own admin privileges".to_string()));
        }
        sqlx::query(sql("UPDATE users SET is_admin = $1 WHERE id = $2"))
            .bind(if is_admin { 1i64 } else { 0i64 })
            .bind(&user_id)
            .execute(&state.db)
            .await
            .map_err(internal)?;
        if is_admin != (existing.is_admin != 0) {
            let action = if is_admin { "user.grant_admin" } else { "user.revoke_admin" };
            audit::record(&state, &requester_id, &client, action, &existing.username, "").await;
        }
    }

    if let Some(email_verified) = payload.email_verified {
        sqlx::query(sql("UPDATE users SET email_verified = $1 WHERE id = $2"))
            .bind(if email_verified { 1i64 } else { 0i64 })
            .bind(&user_id)
            .execute(&state.db)
            .await
            .map_err(internal)?;
        if email_verified != (existing.email_verified != 0) {
            let details = format!("verified {}", yes_no(email_verified));
            audit::record(&state, &requester_id, &client, "user.email_verification", &existing.username, &details).await;
        }
    }

    let user = find_user(&state, &user_id)
        .await
        .map_err(internal)?
        .ok_or((StatusCode::NOT_FOUND, "User not found".to_string()))?;

    Ok(Json(user))
}

pub async fn delete_user(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    client: ClientInfo,
    Path(user_id): Path<String>,
) -> Result<StatusCode, (StatusCode, String)> {
    let requester_id = require_secure_admin(&state, &jar).await?;

    if requester_id == user_id {
        return Err((StatusCode::BAD_REQUEST, "Cannot delete your own account via admin panel".to_string()));
    }

    let existing = find_user(&state, &user_id)
        .await
        .map_err(crate::http::server_errors::hidden)?
        .ok_or((StatusCode::NOT_FOUND, "User not found".to_string()))?;

    crate::teams::handle_departing_user(&state, &user_id).await;
    let file_keys = stored_keys(&state, FileHolder::Account(&user_id)).await;

    sqlx::query(sql("DELETE FROM users WHERE id = $1"))
        .bind(&user_id)
        .execute(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?;

    remove_unused(&state, file_keys);
    crate::trash::purge::remove_orphans(&state).await;
    crate::sharing::access::revoke_user_sessions(&state, &user_id).await;
    audit::record(&state, &requester_id, &client, "user.delete", &existing.username, &existing.email).await;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn revoke_user_sessions(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    client: ClientInfo,
    Path(user_id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let requester_id = require_admin(&state, &jar).await?;
    let existing = find_user(&state, &user_id)
        .await
        .map_err(crate::http::server_errors::hidden)?
        .ok_or((StatusCode::NOT_FOUND, "User not found".to_string()))?;

    let revoked = crate::accounts::sessions::end_all_sessions(&state, &user_id, None).await?;
    crate::sharing::access::revoke_user_sessions(&state, &user_id).await;
    crate::desktop::tokens::revoke_all_devices(&state, &user_id).await.map_err(crate::http::server_errors::hidden)?;
    audit::record(&state, &requester_id, &client, "user.sign_out_everywhere", &existing.username, "").await;

    Ok(Json(serde_json::json!({ "revoked": revoked })))
}
