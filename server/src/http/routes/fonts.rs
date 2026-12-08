use axum::{routing::{delete, get, post}, Router};

use crate::{fonts, AppState};
use crate::http::upload_limits;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/font-policy", get(fonts::policy::get_policy).put(fonts::policy::update_policy))
        .route("/fonts/policy", get(fonts::policy::own_policy))
        .route("/fonts/available", get(fonts::available::available_fonts))
        .route("/fonts/google", get(fonts::handlers::search_google))
        .route("/fonts/files/{id}", get(fonts::handlers::font_file))
        .route("/fonts/libraries/{library}", get(fonts::handlers::get_library))
        .route("/fonts/libraries/{library}/upload", post(fonts::handlers::upload_fonts).layer(upload_limits::file_uploads()))
        .route("/fonts/libraries/{library}/google", post(fonts::handlers::import_google))
        .route("/fonts/libraries/{library}/families/{id}", delete(fonts::handlers::delete_family))
        .route("/fonts/libraries/{library}/files/{id}", delete(fonts::handlers::delete_file))
}
