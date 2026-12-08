use axum::http::StatusCode;

use crate::db::sql;
use crate::packages::models::Package;
use crate::AppState;

type ApiError = (StatusCode, String);

fn internal_error(error: impl ToString) -> ApiError {
    crate::http::server_errors::hidden(error)
}

pub async fn find_by_id(state: &AppState, package_id: &str) -> Result<Option<Package>, ApiError> {
    sqlx::query_as::<_, Package>(sql(
        "SELECT p.id, p.owner_id, COALESCE(h.handle, p.namespace) AS namespace, p.name, p.description, p.visibility, p.created_at \
         FROM packages p LEFT JOIN package_handles h ON h.account_id = p.owner_id WHERE p.id = $1",
    ))
    .bind(package_id)
    .fetch_optional(&state.db)
    .await
    .map_err(internal_error)
}

pub async fn find_owned(state: &AppState, owner_id: &str, name: &str) -> Result<Option<Package>, ApiError> {
    sqlx::query_as::<_, Package>(sql(
        "SELECT id, owner_id, namespace, name, description, visibility, created_at FROM packages WHERE owner_id = $1 AND name = $2",
    ))
    .bind(owner_id)
    .bind(name)
    .fetch_optional(&state.db)
    .await
    .map_err(internal_error)
}

pub async fn list_all(state: &AppState) -> Result<Vec<Package>, ApiError> {
    sqlx::query_as::<_, Package>(sql(
        "SELECT p.id, p.owner_id, COALESCE(h.handle, p.namespace) AS namespace, p.name, p.description, p.visibility, p.created_at, \
         u.username as owner_name, \
         (SELECT v.version FROM package_versions v WHERE v.package_id = p.id ORDER BY v.created_at DESC LIMIT 1) as latest_version \
         FROM packages p JOIN users u ON u.id = p.owner_id \
         LEFT JOIN package_handles h ON h.account_id = p.owner_id \
         ORDER BY p.name ASC",
    ))
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)
}

pub async fn list_visible(state: &AppState, account_id: &str) -> Result<Vec<Package>, ApiError> {
    sqlx::query_as::<_, Package>(sql(
        "SELECT p.id, p.owner_id, COALESCE(h.handle, p.namespace) AS namespace, p.name, p.description, p.visibility, p.created_at, \
         u.username as owner_name, \
         (SELECT v.version FROM package_versions v WHERE v.package_id = p.id ORDER BY v.created_at DESC LIMIT 1) as latest_version \
         FROM packages p JOIN users u ON u.id = p.owner_id \
         LEFT JOIN package_handles h ON h.account_id = p.owner_id \
         WHERE (p.visibility = 'public' OR p.owner_id = $1 \
         OR EXISTS (SELECT 1 FROM package_members m WHERE m.package_id = p.id AND m.user_id = $2) \
         OR EXISTS (SELECT 1 FROM package_teams t WHERE t.package_id = p.id AND (t.team_id = $3 \
         OR t.team_id IN (SELECT tm.team_id FROM team_members tm WHERE tm.user_id = $4)))) \
         ORDER BY p.name ASC",
    ))
    .bind(account_id)
    .bind(account_id)
    .bind(account_id)
    .bind(account_id)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)
}

pub async fn can_view(state: &AppState, package_id: &str, account_id: &str) -> bool {
    sqlx::query_as::<_, (String,)>(sql(
        "SELECT p.id FROM packages p WHERE p.id = $1 \
         AND (p.visibility = 'public' OR p.owner_id = $2 \
         OR EXISTS (SELECT 1 FROM package_members m WHERE m.package_id = p.id AND m.user_id = $3) \
         OR EXISTS (SELECT 1 FROM package_teams t WHERE t.package_id = p.id AND (t.team_id = $4 \
         OR t.team_id IN (SELECT tm.team_id FROM team_members tm WHERE tm.user_id = $5))))",
    ))
    .bind(package_id)
    .bind(account_id)
    .bind(account_id)
    .bind(account_id)
    .bind(account_id)
    .fetch_optional(&state.db)
    .await
    .ok()
    .flatten()
    .is_some()
}
