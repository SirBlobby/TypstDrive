use std::collections::HashSet;

use axum::http::StatusCode;

use crate::db::sql;
use crate::AppState;

type ApiError = (StatusCode, String);

const MAX_HANDLE_LENGTH: usize = 60;
const RESERVED_HANDLES: &[&str] = &["preview", "local", "typstdrive", "typserif", "template"];

pub fn handle_from_username(username: &str) -> Option<String> {
    let mut handle = String::new();
    for character in username.trim().chars().flat_map(char::to_lowercase).take(MAX_HANDLE_LENGTH) {
        if character.is_alphanumeric() || character == '_' {
            handle.push(character);
        } else if !handle.ends_with('-') {
            handle.push('-');
        }
    }
    let trimmed = handle.trim_matches(|character: char| matches!(character, '-' | '_'));
    if trimmed.is_empty() {
        return None;
    }
    let handle = if typst::syntax::is_ident(trimmed) { trimmed.to_string() } else { format!("u-{trimmed}") };
    typst::syntax::is_ident(&handle).then_some(handle)
}

pub fn is_reserved_handle(handle: &str) -> bool {
    RESERVED_HANDLES.contains(&handle)
}

pub struct TakenUsernames {
    usernames: HashSet<String>,
    handles: HashSet<String>,
}

impl TakenUsernames {
    pub async fn load(state: &AppState, except_account_id: &str) -> Result<Self, ApiError> {
        let usernames = sqlx::query_as::<_, (String,)>(sql("SELECT username FROM users WHERE id <> $1"))
            .bind(except_account_id)
            .fetch_all(&state.db)
            .await
            .map_err(crate::http::server_errors::hidden)?;
        let claimed = sqlx::query_as::<_, (String,)>(sql("SELECT handle FROM package_handles WHERE account_id <> $1"))
            .bind(except_account_id)
            .fetch_all(&state.db)
            .await
            .map_err(crate::http::server_errors::hidden)?;

        let mut taken = Self { usernames: HashSet::new(), handles: claimed.into_iter().map(|(handle,)| handle).collect() };
        for (username,) in usernames {
            taken.handles.extend(handle_from_username(&username));
            taken.usernames.insert(username.trim().to_lowercase());
        }
        Ok(taken)
    }

    pub fn contains(&self, username: &str) -> bool {
        self.usernames.contains(&username.trim().to_lowercase())
            || handle_from_username(username).is_some_and(|handle| is_reserved_handle(&handle) || self.handles.contains(&handle))
    }
}

pub async fn check_available(state: &AppState, username: &str, account_id: &str) -> Result<(), ApiError> {
    if username.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "Username cannot be empty".to_string()));
    }
    if TakenUsernames::load(state, account_id).await?.contains(username) {
        return Err((StatusCode::CONFLICT, "That username is taken, reserved or too similar to another one".to_string()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_are_lowercase_package_namespaces() {
        assert_eq!(handle_from_username("Oskar").as_deref(), Some("oskar"));
        assert_eq!(handle_from_username(" Ana B. Smith ").as_deref(), Some("ana-b-smith"));
        assert_eq!(handle_from_username("Research (2)").as_deref(), Some("research-2"));
        assert_eq!(handle_from_username("42bob").as_deref(), Some("u-42bob"));
        assert_eq!(handle_from_username("!!!"), None);
    }

    #[test]
    fn similar_and_reserved_usernames_are_taken() {
        let taken = TakenUsernames { usernames: HashSet::from(["ana b".to_string()]), handles: HashSet::from(["ana-b".to_string()]) };
        assert!(taken.contains("Ana B"));
        assert!(taken.contains("ana.b"));
        assert!(taken.contains("Local"));
        assert!(!taken.contains("ana"));
    }
}
