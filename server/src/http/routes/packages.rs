use axum::{routing::{delete, get, post, put}, Router};

use crate::{packages, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/package-policy", get(packages::policy::get_policy).put(packages::policy::update_policy))
        .route("/packages", get(packages::registry::list_packages))
        .route("/packages/publish", post(packages::publish::publish_package))
        .route("/packages/policy", get(packages::policy::own_policy))
        .route("/packages/{package_id}", get(packages::registry::list_versions).delete(packages::registry::delete_package))
        .route("/packages/{package_id}/access", get(packages::sharing::get_access))
        .route("/packages/{package_id}/access/visibility", put(packages::sharing::update_visibility))
        .route("/packages/{package_id}/access/users", post(packages::sharing::add_user))
        .route("/packages/{package_id}/access/users/{user_id}", delete(packages::sharing::remove_user))
        .route("/packages/{package_id}/access/teams", post(packages::sharing::add_team))
        .route("/packages/{package_id}/access/teams/{team_id}", delete(packages::sharing::remove_team))
}
