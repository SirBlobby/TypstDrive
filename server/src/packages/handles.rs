use axum::http::StatusCode;
use sqlx::AnyConnection;

use crate::accounts::usernames::{handle_from_username, is_reserved_handle, TakenUsernames};
use crate::db::sql;
use crate::AppState;

type ApiError = (StatusCode, String);

const MAX_CLAIM_ATTEMPTS: usize = 5;

fn internal_error(error: impl ToString) -> ApiError {
    crate::http::server_errors::hidden(error)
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
    free_handle_for(state, account_id, &username).await
}

pub async fn free_handle_for(state: &AppState, account_id: &str, username: &str) -> Result<String, ApiError> {
    let base = handle_from_username(username).unwrap_or_else(|| "user".to_string());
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
    Err((StatusCode::CONFLICT, "Could not reserve your package namespace. Try again.".to_string()))
}

pub fn clean_handle(requested: &str) -> Result<String, ApiError> {
    let handle = requested.trim().trim_start_matches('@').to_lowercase();
    if handle_from_username(&handle).as_deref() != Some(handle.as_str()) {
        return Err((
            StatusCode::BAD_REQUEST,
            "A namespace uses lowercase letters, digits, '-' and '_', starts with a letter and ends with a letter or digit".to_string(),
        ));
    }
    if is_reserved_handle(&handle) {
        return Err((StatusCode::CONFLICT, "That namespace is reserved".to_string()));
    }
    Ok(handle)
}

async fn published_package_count(state: &AppState, account_id: &str) -> Result<i64, ApiError> {
    let (count,) = sqlx::query_as::<_, (i64,)>(sql("SELECT CAST(COUNT(*) AS BIGINT) FROM packages WHERE owner_id = $1"))
        .bind(account_id)
        .fetch_one(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(count)
}

/// Validates a requested namespace for an account and returns it when it differs from the current one.
/// The namespace is locked once the account has published, because `@old/name` imports would stop resolving.
pub async fn check_change(state: &AppState, account_id: &str, requested: &str) -> Result<Option<String>, ApiError> {
    let handle = clean_handle(requested)?;
    if handle_for(state, account_id).await? == handle {
        return Ok(None);
    }
    if published_package_count(state, account_id).await? > 0 {
        return Err((StatusCode::CONFLICT, "The namespace cannot change after the first package is published".to_string()));
    }
    if TakenUsernames::load(state, account_id).await?.contains(&handle) {
        return Err((StatusCode::CONFLICT, "That namespace is taken, reserved or too similar to a username".to_string()));
    }
    Ok(Some(handle))
}

pub async fn store(connection: &mut AnyConnection, account_id: &str, handle: &str) -> Result<(), ApiError> {
    let (published,) = sqlx::query_as::<_, (i64,)>(sql("SELECT CAST(COUNT(*) AS BIGINT) FROM packages WHERE owner_id = $1"))
        .bind(account_id)
        .fetch_one(&mut *connection)
        .await
        .map_err(internal_error)?;
    if published > 0 {
        return Err((StatusCode::CONFLICT, "The namespace cannot change after the first package is published".to_string()));
    }
    sqlx::query(sql("DELETE FROM package_handles WHERE account_id = $1"))
        .bind(account_id)
        .execute(&mut *connection)
        .await
        .map_err(internal_error)?;
    let inserted = sqlx::query(sql("INSERT INTO package_handles (handle, account_id) VALUES ($1, $2)"))
        .bind(handle)
        .bind(account_id)
        .execute(&mut *connection)
        .await;
    match inserted {
        Ok(_) => Ok(()),
        Err(sqlx::Error::Database(error)) if error.is_unique_violation() => {
            Err((StatusCode::CONFLICT, "That namespace was just taken. Choose another one.".to_string()))
        }
        Err(error) => Err(internal_error(error)),
    }
}

pub async fn claim_for_existing_accounts(state: &AppState) {
    let accounts = sqlx::query_as::<_, (String,)>(sql(
        "SELECT u.id FROM users u LEFT JOIN package_handles h ON h.account_id = u.id \
         WHERE h.account_id IS NULL \
         AND (u.account_kind = 'team' OR EXISTS (SELECT 1 FROM packages p WHERE p.owner_id = u.id)) \
         ORDER BY u.created_at, u.id",
    ))
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();
    for (account_id,) in accounts {
        if let Err((_, message)) = claim(state, &account_id).await {
            tracing::warn!("Could not reserve a package namespace for {account_id}: {message}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::clean_handle;

    #[test]
    fn namespaces_must_already_be_normalized() {
        assert_eq!(clean_handle(" @Research ").unwrap(), "research");
        assert_eq!(clean_handle("lab_2").unwrap(), "lab_2");
        assert!(clean_handle("my lab").is_err());
        assert!(clean_handle("-lab").is_err());
        assert!(clean_handle("2lab").is_err());
        assert!(clean_handle("").is_err());
        assert!(clean_handle("preview").is_err());
        assert!(clean_handle(&"a".repeat(61)).is_err());
    }
}
