use axum::{routing::{delete, get, post, put}, Router};

use crate::{api, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/api-access", get(api::limits::overview))
        .route("/admin/api-access/defaults", put(api::limits::update_defaults))
        .route("/admin/api-access/users/{id}", put(api::limits::update_user_limits))
        .route("/keys", get(api::keys::list_keys).post(api::keys::create_key))
        .route("/keys/usage", get(api::keys::get_aggregate_usage))
        .route("/keys/limits", get(api::limits::own_limits))
        .route("/keys/{id}", delete(api::keys::delete_key))
        .route("/keys/{id}/regenerate", post(api::keys::regenerate_key))
}
