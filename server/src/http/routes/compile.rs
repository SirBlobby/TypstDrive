use axum::{routing::{get, post}, Router};

use crate::{compile, AppState};
use crate::http::{origin_guard, upload_limits};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/latex-policy", get(compile::latex::policy::get_policy).put(compile::latex::policy::update_policy))
        .route("/admin/lsp-policy", get(compile::lsp::policy::get_policy).put(compile::lsp::policy::update_policy))
        .route("/admin/live-preview-policy", get(compile::live::policy::get_policy).put(compile::live::policy::update_policy))
        .route("/compile", post(compile::handlers::compile_handler))
        .route("/sync/cursor", post(compile::sync::cursor_handler))
        .route("/sync/click", post(compile::sync::click_handler))
        .route("/format", post(compile::format::format_handler))
        .route("/export/{format}", post(compile::handlers::export_handler))
        .route("/export/pandoc/{format}", post(compile::pandoc::pandoc_export_handler))
        .route("/import/pandoc", post(compile::pandoc::pandoc_import_handler).layer(upload_limits::file_uploads()))
        .route("/lsp/{id}", get(compile::lsp::lsp_handler).layer(axum::middleware::from_fn(origin_guard::same_origin_sockets)))
        .route("/projects/{id}/lsp", get(compile::lsp::project_lsp_handler).layer(axum::middleware::from_fn(origin_guard::same_origin_sockets)))
        .route("/latex/policy", get(compile::latex::policy::own_policy))
        .route("/lsp/policy", get(compile::lsp::policy::own_policy))
}
