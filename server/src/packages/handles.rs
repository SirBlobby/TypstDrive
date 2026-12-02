use axum::http::StatusCode;

use crate::accounts::usernames::{handle_from_username, is_reserved_handle, TakenUsernames};
use crate::db::sql;
use crate::AppState;

type ApiError = (StatusCode, String);

const MAX_CLAIM_ATTEMPTS: usize = 5;

fn internal_error(error: impl ToString) -> ApiError {
    crate::server_errors::hidden(error)
}

async fn claimed_handle(state: &AppState, account_id: &str) -> Result<Option<String>, ApiError> {
    let claimed = sqlx::query_as::<_, (String,)>(sql("SELECT handle FROM package_handles WHERE account_id = $1"))
        .bind(account_id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(claimed.map(|(handle,)| handle))
}

async fn is_claimed(state: &AppState, handle: &str) -> Result<bool, ApiError> {
    let owner = sqlx::query_as::<_, (String,)>(sql("SELECT account_id FROM package_handles WHERE handle = $1"))
        .bind(handle)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(owner.is_some())
}

async fn free_handle(state: &AppState, account_id: &str) -> Result<String, ApiError> {
    let (username,) = sqlx::query_as::<_, (String,)>(sql("SELECT username FROM users WHERE id = $1"))
        .bind(account_id)
        .fetch_one(&state.db)
        .await
        .map_err(internal_error)?;
    let base = handle_from_username(&username).unwrap_or_else(|| "user".to_string());
    if !is_reserved_handle(&base) && !is_claimed(state, &base).await? {
        return Ok(base);
    }

    let taken = TakenUsernames::load(state, account_id).await?;
    let mut number = 2;
    loop {
        let candidate = format!("{base}-{number}");
        if !taken.contains(&candidate) {
            return Ok(candidate);
        }
        number += 1;
    }
}

pub async fn handle_for(state: &AppState, account_id: &str) -> Result<String, ApiError> {
    match claimed_handle(state, account_id).await? {
        Some(handle) => Ok(handle),
        None => free_handle(state, account_id).await,
    }
}

pub async fn claim(state: &AppState, account_id: &str) -> Result<String, ApiError> {
    for _ in 0..MAX_CLAIM_ATTEMPTS {
        if let Some(handle) = claimed_handle(state, account_id).await? {
            return Ok(handle);
        }
        let handle = free_handle(state, account_id).await?;
        let inserted = sqlx::query(sql("INSERT INTO package_handles (handle, account_id) VALUES ($1, $2)"))
            .bind(&handle)
            .bind(account_id)
            .execute(&state.db)
            .await;
        match inserted {
            Ok(_) => return Ok(handle),
            Err(sqlx::Error::Database(error)) if error.is_unique_violation() => continue,
            Err(error) => return Err(internal_error(error)),
        }
    }
    Err((StatusCode::CONFLICT, "Could not reserve your package name space. Try again.".to_string()))
}

pub async fn claim_for_existing_publishers(state: &AppState) {
    let publishers = sqlx::query_as::<_, (String,)>(sql(
        "SELECT DISTINCT p.owner_id FROM packages p \
         LEFT JOIN package_handles h ON h.account_id = p.owner_id \
         WHERE h.account_id IS NULL ORDER BY p.owner_id",
    ))
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();
    for (account_id,) in publishers {
        if let Err((_, message)) = claim(state, &account_id).await {
            tracing::warn!("Could not reserve a package name space for {account_id}: {message}");
        }
    }
}
