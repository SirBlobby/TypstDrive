use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    Json,
};
use axum_extra::extract::cookie::{CookieJar, SignedCookieJar};
use std::time::Duration;
use uuid::Uuid;

use crate::{
    accounts::{auth_settings, avatars, client_info::ClientInfo, login_guard::LockoutRules, lookup, passwords, sessions, sign_in, usernames, verification},
    accounts::models::{User, UserProfile, RegisterRequest, LoginRequest, ChangePasswordRequest, UpdateProfileRequest},
    AppState,
};
use crate::db::sql;

type ApiError = (StatusCode, String);

const LOGIN_SCOPE: &str = "login";
const REGISTER_SCOPE: &str = "register";
const CURRENT_PASSWORD_SCOPE: &str = "current_password";

const REGISTER_RULES: LockoutRules = LockoutRules {
    max_failures: 15,
    lockout: Duration::from_secs(60 * 60),
};

pub async fn profile_for(state: &AppState, user: User) -> UserProfile {
    let avatar_updated_at = avatars::avatar_updated_at(state, &user.id).await;
    let has_password = passwords::has_password(&user.password_hash);
    UserProfile { user, avatar_updated_at, has_password }
}

fn session_user_id(jar: &SignedCookieJar) -> Result<String, ApiError> {
    jar.get("session_user_id")
        .map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))
}

async fn current_user(state: &AppState, user_id: &str) -> Result<User, ApiError> {
    lookup::user_by_id(state, user_id)
        .await?
        .ok_or((StatusCode::UNAUTHORIZED, "User not found".to_string()))
}

pub async fn register(
    State(state): State<AppState>,
    client: ClientInfo,
    Json(payload): Json<RegisterRequest>,
) -> Result<Json<User>, ApiError> {
    let policy = crate::accounts::policy::load_policy(&state).await;
    let settings = auth_settings::load(&state).await;
    if !policy.registration_enabled || !settings.password_login_enabled {
        return Err((StatusCode::FORBIDDEN, "Registration is disabled on this instance".to_string()));
    }

    if payload.username.is_empty() || payload.password.is_empty() || payload.email.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Username, email, and password cannot be empty".to_string()));
    }

    state.login_guard.ensure_allowed(REGISTER_SCOPE, &payload.email, &client.ip_address)?;
    state.login_guard.record_failure(REGISTER_SCOPE, &payload.email, &client.ip_address, REGISTER_RULES);

    policy.check_email_domain(&payload.email)?;
    usernames::check_available(&state, &payload.username, "").await?;
    passwords::check_account_password(&state, &payload.password).await?;

    let password_hash = passwords::hash_password(&payload.password)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let user_id = Uuid::new_v4().to_string();

    let inserted = sqlx::query(sql("INSERT INTO users (id, username, email, password_hash, email_verified) VALUES ($1, $2, $3, $4, $5)"))
        .bind(&user_id)
        .bind(&payload.username)
        .bind(payload.email.trim())
        .bind(&password_hash)
        .bind(0i64)
        .execute(&state.db)
        .await;

    match inserted {
        Ok(_) => {}
        Err(sqlx::Error::Database(err)) if err.is_unique_violation() => {
            return Err((StatusCode::CONFLICT, "Username or email already exists".to_string()));
        }
        Err(err) => return Err(crate::http::server_errors::hidden(err)),
    }

    let user = current_user(&state, &user_id).await?;
    verification::send_verification_quietly(&state, &user.id, &user.username, &user.email).await;
    Ok(Json(user))
}

pub async fn login(
    State(state): State<AppState>,
    client: ClientInfo,
    jar: CookieJar,
    Json(payload): Json<LoginRequest>,
) -> Result<(CookieJar, Json<sign_in::SignInResult>), ApiError> {
    let settings = auth_settings::load(&state).await;
    state.login_guard.ensure_allowed(LOGIN_SCOPE, &payload.email, &client.ip_address)?;

    let user = lookup::user_by_email(&state, &payload.email).await?;
    let verified = passwords::verify_login(&payload.password, user.as_ref().map(|user| user.password_hash.as_str())).await;
    let (user, from_directory) = match user {
        Some(user) if verified => (user, false),
        _ => match directory_user(&state, &settings, &payload.email, &payload.password).await? {
            Some(user) => (user, true),
            None => {
                state.login_guard.record_failure(LOGIN_SCOPE, &payload.email, &client.ip_address, settings.lockout_rules());
                return Err((StatusCode::UNAUTHORIZED, "Invalid email or password".to_string()));
            }
        },
    };

    if !from_directory && !settings.password_login_enabled && user.is_admin == 0 {
        return Err((StatusCode::FORBIDDEN, "Password sign-in is disabled. Use single sign-on instead.".to_string()));
    }
    if auth_settings::verification_required(&state, &settings) && user.email_verified == 0 {
        return Err((
            StatusCode::PRECONDITION_REQUIRED,
            "Verify your email address before signing in. Check your inbox for the link.".to_string(),
        ));
    }

    state.login_guard.record_success(LOGIN_SCOPE, &payload.email);
    let change_password = user.password_change_required != 0;
    if change_password {
        passwords::temporary::redeem(&state, &user).await?;
    }
    sign_in::complete(&state, jar, &user, sign_in::FirstStep::Password, change_password, &client).await
}

async fn directory_user(state: &AppState, settings: &auth_settings::AuthSettings, login: &str, password: &str) -> Result<Option<User>, ApiError> {
    match crate::accounts::sso::ldap::sign_in(state, settings, login, password).await {
        Ok(Some(user_id)) => lookup::user_by_id(state, &user_id).await,
        Ok(None) => Ok(None),
        Err(message) => Err((StatusCode::FORBIDDEN, message)),
    }
}

async fn check_current_password(state: &AppState, user: &User, password: &str, client: &ClientInfo) -> Result<(), ApiError> {
    state.login_guard.ensure_allowed(CURRENT_PASSWORD_SCOPE, &user.id, &client.ip_address)?;
    if !passwords::verify_password(password, &user.password_hash).await {
        let rules = auth_settings::load(state).await.lockout_rules();
        state.login_guard.record_failure(CURRENT_PASSWORD_SCOPE, &user.id, &client.ip_address, rules);
        return Err((StatusCode::FORBIDDEN, "Invalid current password".to_string()));
    }
    state.login_guard.record_success(CURRENT_PASSWORD_SCOPE, &user.id);
    Ok(())
}

async fn confirm_password_for_email_change(state: &AppState, user: &User, password: Option<&str>, client: &ClientInfo) -> Result<(), ApiError> {
    if !passwords::has_password(&user.password_hash) {
        return Ok(());
    }
    let password = password
        .filter(|password| !password.is_empty())
        .ok_or((StatusCode::FORBIDDEN, "Enter your current password to change your email".to_string()))?;
    check_current_password(state, user, password, client).await
}

pub async fn update_profile(
    State(state): State<AppState>,
    client: ClientInfo,
    jar: SignedCookieJar,
    Json(payload): Json<UpdateProfileRequest>,
) -> Result<Json<UserProfile>, ApiError> {
    let user_id = session_user_id(&jar)?;

    if payload.username.is_empty() || payload.email.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Username and email cannot be empty".to_string()));
    }

    let current = current_user(&state, &user_id).await?;
    let email_changed = !payload.email.trim().eq_ignore_ascii_case(&current.email);

    if current.is_admin == 0 {
        let policy = crate::accounts::policy::load_policy(&state).await;
        if payload.username != current.username && !policy.allow_username_change {
            return Err((StatusCode::FORBIDDEN, "Changing your username is disabled on this instance".to_string()));
        }
        if email_changed {
            if !policy.allow_email_change {
                return Err((StatusCode::FORBIDDEN, "Changing your email is disabled on this instance".to_string()));
            }
            policy.check_email_domain(&payload.email)?;
        }
    }

    if payload.username != current.username {
        usernames::check_available(&state, &payload.username, &user_id).await?;
    }
    if email_changed {
        confirm_password_for_email_change(&state, &current, payload.current_password.as_deref(), &client).await?;
    }

    let email_verified = if email_changed { 0i64 } else { current.email_verified };
    let result = sqlx::query(sql("UPDATE users SET username = $1, email = $2, email_verified = $3 WHERE id = $4"))
        .bind(&payload.username)
        .bind(payload.email.trim())
        .bind(email_verified)
        .bind(&user_id)
        .execute(&state.db)
        .await;

    match result {
        Ok(_) => {
            let user = current_user(&state, &user_id).await?;
            if email_changed {
                verification::send_verification_quietly(&state, &user.id, &user.username, &user.email).await;
            }
            Ok(Json(profile_for(&state, user).await))
        }
        Err(sqlx::Error::Database(err)) if err.is_unique_violation() => {
            Err((StatusCode::CONFLICT, "Username or email already exists".to_string()))
        }
        Err(err) => Err(crate::http::server_errors::hidden(err)),
    }
}

pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
    jar: CookieJar,
) -> Result<(CookieJar, StatusCode), ApiError> {
    sessions::end_session(&state, &headers).await;
    Ok((sessions::without_session(jar), StatusCode::OK))
}

pub async fn me(
    State(state): State<AppState>,
    jar: SignedCookieJar,
) -> Result<Json<UserProfile>, ApiError> {
    let user_id = session_user_id(&jar)?;
    let user = current_user(&state, &user_id).await?;
    Ok(Json(profile_for(&state, user).await))
}

pub async fn change_password(
    State(state): State<AppState>,
    sessions::CurrentSession(session): sessions::CurrentSession,
    client: ClientInfo,
    Json(payload): Json<ChangePasswordRequest>,
) -> Result<StatusCode, ApiError> {
    passwords::check_account_password(&state, &payload.new_password).await?;

    let user = current_user(&state, &session.user_id).await?;
    if passwords::has_password(&user.password_hash) {
        check_current_password(&state, &user, &payload.current_password, &client).await?;
    }

    let new_password_hash = passwords::hash_password(&payload.new_password)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    sqlx::query(sql(
        "UPDATE users SET password_hash = $1, password_change_required = 0, temporary_password_expires_at = NULL WHERE id = $2",
    ))
        .bind(&new_password_hash)
        .bind(&session.user_id)
        .execute(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?;

    sessions::end_all_sessions(&state, &session.user_id, Some(&session.session_id)).await?;
    crate::desktop::tokens::revoke_all_devices(&state, &session.user_id).await.map_err(crate::http::server_errors::hidden)?;
    Ok(StatusCode::OK)
}
