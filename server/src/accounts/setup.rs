use axum::{extract::State, http::StatusCode, Json};
use axum_extra::extract::cookie::CookieJar;
use uuid::Uuid;


use crate::{
    accounts::models::{SetupRequest, SetupStatus, User},
    AppState,
};
use crate::db::sql;

async fn has_users(state: &AppState) -> Result<bool, (StatusCode, String)> {
    let (user_count,): (i64,) = sqlx::query_as(sql("SELECT COUNT(*) FROM users"))
        .fetch_one(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?;
    Ok(user_count > 0)
}

pub async fn setup_status(
    State(state): State<AppState>,
) -> Result<Json<SetupStatus>, (StatusCode, String)> {
    Ok(Json(SetupStatus {
        needs_setup: !has_users(&state).await?,
        registration_enabled: crate::accounts::policy::load_policy(&state).await.registration_enabled,
    }))
}

pub async fn run_setup(
    State(state): State<AppState>,
    client: crate::accounts::client_info::ClientInfo,
    jar: CookieJar,
    Json(payload): Json<SetupRequest>,
) -> Result<(CookieJar, Json<User>), (StatusCode, String)> {
    if has_users(&state).await? {
        return Err((StatusCode::FORBIDDEN, "Setup has already been completed".to_string()));
    }

    if payload.username.is_empty() || payload.password.is_empty() || payload.email.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Username, email, and password cannot be empty".to_string()));
    }
    crate::accounts::passwords::check_account_password(&state, &payload.password).await?;

    let password_hash = crate::accounts::passwords::hash_password(&payload.password)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let user_id = Uuid::new_v4().to_string();

    sqlx::query(sql("INSERT INTO users (id, username, email, password_hash, is_admin, email_verified) VALUES ($1, $2, $3, $4, $5, $6)"))
    .bind(&user_id)
    .bind(&payload.username)
    .bind(&payload.email)
    .bind(&password_hash)
    .bind(1i64)
    .bind(1i64)
    .execute(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    let user = sqlx::query_as::<_, User>(sql("SELECT id, username, email, password_hash, is_admin, email_verified FROM users WHERE id = $1"))
    .bind(&user_id)
    .fetch_one(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    let cookie = crate::accounts::sessions::start_session(&state, &user.id, &client).await?;

    Ok((jar.add(cookie), Json(user)))
}
