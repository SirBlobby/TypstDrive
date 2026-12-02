use axum::extract::{FromRequestParts, OriginalUri};
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use axum::http::{Method, StatusCode};
use axum_extra::extract::cookie::{Key, SignedCookieJar};

use crate::desktop::spaces::{readable_space, writable_space};
use crate::AppState;

pub struct SignedInUser(pub String);

pub struct ActingAccount(pub String);

const DESKTOP_ROUTE_PREFIX: &str = "/api/desktop/";

fn not_logged_in() -> (StatusCode, String) {
    (StatusCode::UNAUTHORIZED, "Not logged in".to_string())
}

fn is_desktop_route(parts: &Parts) -> bool {
    let path = parts.extensions.get::<OriginalUri>().map_or_else(|| parts.uri.path(), |original| original.0.path());
    path.starts_with(DESKTOP_ROUTE_PREFIX)
}

impl FromRequestParts<AppState> for SignedInUser {
    type Rejection = (StatusCode, String);

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        if parts.headers.contains_key(AUTHORIZATION) && is_desktop_route(parts) {
            let user_id = crate::desktop::authenticate(state, &parts.headers).await?;
            return Ok(SignedInUser(user_id));
        }
        let jar = SignedCookieJar::<Key>::from_request_parts(parts, state).await.map_err(|_| not_logged_in())?;
        jar.get("session_user_id")
            .map(|cookie| SignedInUser(cookie.value().to_string()))
            .ok_or_else(not_logged_in)
    }
}

fn is_read_only(method: &Method) -> bool {
    matches!(*method, Method::GET | Method::HEAD)
}

impl FromRequestParts<AppState> for ActingAccount {
    type Rejection = (StatusCode, String);

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        if !parts.headers.contains_key(AUTHORIZATION) || !is_desktop_route(parts) {
            let SignedInUser(account_id) = SignedInUser::from_request_parts(parts, state).await?;
            return Ok(ActingAccount(account_id));
        }
        let account_id = if is_read_only(&parts.method) {
            readable_space(state, &parts.headers).await?
        } else {
            writable_space(state, &parts.headers).await?
        };
        Ok(ActingAccount(account_id))
    }
}

#[cfg(test)]
mod tests {
    use super::is_read_only;
    use axum::http::Method;

    #[test]
    fn only_reading_methods_are_open_to_team_viewers() {
        assert!(is_read_only(&Method::GET));
        for method in [Method::POST, Method::PUT, Method::PATCH, Method::DELETE] {
            assert!(!is_read_only(&method));
        }
    }
}
