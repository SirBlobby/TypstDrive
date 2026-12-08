use axum::{routing::get, Router};

use crate::{compile, realtime, AppState};
use crate::http::origin_guard;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/preview/document/{id}", get(compile::live::handlers::document_preview).layer(axum::middleware::from_fn(origin_guard::same_origin_sockets)))
        .route("/preview/project/{id}", get(compile::live::handlers::project_preview).layer(axum::middleware::from_fn(origin_guard::same_origin_sockets)))
        .route("/{id}", get(realtime::yjs::yjs_handler).layer(axum::middleware::from_fn(origin_guard::same_origin_sockets)))
}
