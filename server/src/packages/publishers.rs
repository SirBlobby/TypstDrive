use axum::http::StatusCode;
use serde::Serialize;

use crate::packages::handles;
use crate::teams::handlers::user_teams;
use crate::teams::TeamRole;
use crate::AppState;

type ApiError = (StatusCode, String);

#[derive(Serialize)]
pub struct Publisher {
    pub account_id: String,
    pub handle: String,
    pub name: String,
    pub is_team: bool,
}

/// The accounts whose namespace this user may publish under: their own, and every team where they can change content.
pub async fn available(state: &AppState, user_id: &str) -> Result<Vec<Publisher>, ApiError> {
    let (username,) = sqlx::query_as::<_, (String,)>(crate::db::sql("SELECT username FROM users WHERE id = $1"))
        .bind(user_id)
        .fetch_one(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?;
    let mut publishers = vec![Publisher {
        account_id: user_id.to_string(),
        handle: handles::handle_for(state, user_id).await?,
        name: username,
        is_team: false,
    }];

    let teams = user_teams(state, user_id).await.map_err(crate::http::server_errors::hidden)?;
    for team in teams {
        if !TeamRole::parse(&team.role).is_some_and(TeamRole::can_change_content) {
            continue;
        }
        let handle = match team.namespace {
            Some(handle) => handle,
            None => handles::handle_for(state, &team.id).await?,
        };
        publishers.push(Publisher { account_id: team.id, handle, name: team.name, is_team: true });
    }
    Ok(publishers)
}

pub async fn check_can_publish_as(state: &AppState, user_id: &str, account_id: &str) -> Result<(), ApiError> {
    if account_id == user_id {
        return Ok(());
    }
    let can_publish = crate::teams::policy::load_policy(state).await.enabled
        && crate::teams::membership(state, account_id, user_id).await.is_some_and(TeamRole::can_change_content);
    if can_publish {
        Ok(())
    } else {
        Err((StatusCode::FORBIDDEN, "You cannot publish under that namespace".to_string()))
    }
}
