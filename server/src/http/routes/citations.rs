use axum::{routing::{delete, get, patch, post, put}, Router};

use crate::{citations, AppState};
use crate::http::upload_limits;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/citation-policy", get(citations::policy::get_policy).put(citations::policy::update_policy))
        .route("/citations/policy", get(citations::policy::own_policy))
        .route("/citations/lookup", post(citations::entries::lookup))
        .route("/references", get(citations::library::handlers::libraries))
        .route("/references/{library}", get(citations::library::handlers::get_library))
        .route("/references/{library}/items", post(citations::library::handlers::add_item))
        .route("/references/{library}/items/remove", post(citations::library::handlers::remove_items))
        .route("/references/{library}/items/{id}", put(citations::library::handlers::update_item))
        .route("/references/{library}/lookup", post(citations::library::handlers::look_up_item))
        .route("/references/{library}/collections", post(citations::library::handlers::create_collection))
        .route("/references/{library}/collections/{id}", patch(citations::library::handlers::rename_collection).delete(citations::library::handlers::delete_collection))
        .route("/references/{library}/collections/{id}/items", post(citations::library::handlers::change_membership))
        .route("/references/{library}/import/preview", post(citations::library::handlers::preview_import).layer(upload_limits::encoded_uploads()))
        .route("/references/{library}/import/apply", post(citations::library::handlers::apply_import).layer(upload_limits::encoded_uploads()))
        .route("/references/{library}/export", get(citations::library::handlers::export))
        .route("/citations/orcid/{id}", get(citations::orcid::lookup))
        .route("/citations/zotero", get(citations::zotero::account::status).put(citations::zotero::account::connect).delete(citations::zotero::account::disconnect))
        .route("/citations/zotero/libraries", get(citations::zotero::account::libraries))
        .route("/citations/zotero/collections", get(citations::zotero::account::collections))
        .route("/citations/syncs/{id}", delete(citations::sync::delete_sync))
        .route("/citations/syncs/{id}/run", post(citations::sync::run_sync))
        .route("/citations/{kind}/{id}/files", get(citations::entries::list_files))
        .route("/citations/{kind}/{id}/entries", post(citations::entries::add_entry))
        .route("/citations/{kind}/{id}/syncs", get(citations::sync::list_syncs).post(citations::sync::create_sync))
}
