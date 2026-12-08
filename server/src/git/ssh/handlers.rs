use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;

use super::{generate, key_comment, key_name, SshKeyView};
use crate::accounts::signed_in::SignedInUser;
use crate::db::sql;
use crate::git::policy::load_policy;
use crate::git::rate_limit::check_rate;
use crate::git::{internal_error, ApiError};
use crate::security::sealed_secrets;
use crate::AppState;

pub async fn get_key(State(state): State<AppState>, SignedInUser(user_id): SignedInUser) -> Result<Json<Option<SshKeyView>>, ApiError> {
    let row = sqlx::query_as::<_, (String, String, String)>(sql("SELECT public_key, fingerprint, created_at FROM ssh_keys WHERE user_id = $1"))
        .bind(&user_id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(Json(row.map(|(public_key, fingerprint, created_at)| SshKeyView { public_key, fingerprint, created_at })))
}

pub async fn create_key(State(state): State<AppState>, SignedInUser(user_id): SignedInUser) -> Result<Json<SshKeyView>, ApiError> {
    load_policy(&state).await.check_ssh_keys()?;
    check_rate(&user_id)?;
    let key = generate(&key_comment(&state, &user_id).await?)?;
    let sealed = sealed_secrets::seal(&state.key, &key_name(&user_id), &key.private_key);

    let mut transaction = state.db.begin().await.map_err(internal_error)?;
    sqlx::query(sql("DELETE FROM ssh_keys WHERE user_id = $1")).bind(&user_id).execute(&mut *transaction).await.map_err(internal_error)?;
    sqlx::query(sql("INSERT INTO ssh_keys (user_id, public_key, fingerprint, private_key_sealed) VALUES ($1, $2, $3, $4)"))
        .bind(&user_id)
        .bind(&key.public_key)
        .bind(&key.fingerprint)
        .bind(&sealed)
        .execute(&mut *transaction)
        .await
        .map_err(internal_error)?;
    let (created_at,) = sqlx::query_as::<_, (String,)>(sql("SELECT created_at FROM ssh_keys WHERE user_id = $1"))
        .bind(&user_id)
        .fetch_one(&mut *transaction)
        .await
        .map_err(internal_error)?;
    transaction.commit().await.map_err(internal_error)?;
    Ok(Json(SshKeyView { public_key: key.public_key, fingerprint: key.fingerprint, created_at }))
}

pub async fn delete_key(State(state): State<AppState>, SignedInUser(user_id): SignedInUser) -> Result<StatusCode, ApiError> {
    let deleted = sqlx::query(sql("DELETE FROM ssh_keys WHERE user_id = $1")).bind(&user_id).execute(&state.db).await.map_err(internal_error)?;
    if deleted.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, "You have no SSH key".to_string()));
    }
    Ok(StatusCode::NO_CONTENT)
}
