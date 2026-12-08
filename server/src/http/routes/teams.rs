use axum::{routing::{delete, get, patch, post}, Router};

use crate::{teams, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/teams", get(teams::admin::list_all_teams))
        .route("/admin/teams/{id}", delete(teams::admin::delete_any_team))
        .route("/admin/team-policy", get(teams::policy::get_policy).put(teams::policy::update_policy))
        .route("/teams", get(teams::handlers::list_teams).post(teams::handlers::create_team))
        .route("/teams/policy", get(teams::policy::own_policy))
        .route("/teams/{id}", get(teams::handlers::get_team).patch(teams::settings::update_team).delete(teams::handlers::delete_team))
        .route("/teams/{id}/members", post(teams::members::add_member))
        .route("/teams/{id}/members/{user_id}", patch(teams::members::change_member_role).delete(teams::members::remove_member))
        .route("/teams/{id}/members/{user_id}/transfer", post(teams::members::transfer_ownership))
}
