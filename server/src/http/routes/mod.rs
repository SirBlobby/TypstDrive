mod accounts;
mod admin;
mod api_keys;
mod appearance;
mod citations;
mod compile;
mod desktop;
mod device_links;
mod drive;
mod fonts;
mod git;
mod integrations;
mod notifications;
mod organize;
mod live;
mod packages;
mod public_api;
mod sharing;
mod teams;

use axum::{routing::get, Router};
use tower_http::trace::TraceLayer;

use crate::http::{request_context, request_trace::request_span, security_headers, static_files};
use crate::{metrics, AppState};

fn api_routes() -> Router<AppState> {
    Router::new()
        .merge(accounts::routes())
        .merge(admin::routes())
        .merge(api_keys::routes())
        .merge(appearance::routes())
        .merge(citations::routes())
        .merge(compile::routes())
        .merge(device_links::routes())
        .merge(drive::routes())
        .merge(fonts::routes())
        .merge(git::routes())
        .merge(integrations::routes())
        .merge(notifications::routes())
        .merge(organize::routes())
        .merge(packages::routes())
        .merge(sharing::routes())
        .merge(teams::routes())
}

pub fn build_router(state: AppState) -> Router {
    let static_dir = std::env::var("STATIC_DIR").unwrap_or_else(|_| "../build".to_string());

    Router::new()
        .nest(
            "/api",
            api_routes()
                .nest("/desktop", desktop::routes())
                .layer(axum::middleware::from_fn(metrics::middleware::time_requests))
                .layer(TraceLayer::new_for_http().make_span_with(request_span)),
        )
        .nest(
            "/v1",
            public_api::routes().layer(axum::middleware::from_fn(metrics::middleware::time_requests)).layer(TraceLayer::new_for_http().make_span_with(request_span)),
        )
        .nest("/yjs", live::routes().layer(TraceLayer::new_for_http().make_span_with(request_span)))
        .route("/pdf/{slug}", get(crate::sharing::public_links::serve::serve_pdf).layer(TraceLayer::new_for_http().make_span_with(request_span)))
        .route("/image/{file}", get(crate::drive::drawing_images::serve_public_image).layer(TraceLayer::new_for_http().make_span_with(request_span)))
        .route("/dav", axum::routing::any(crate::integrations::webdav::handle).layer(crate::http::upload_limits::file_uploads()))
        .route("/dav/{*path}", axum::routing::any(crate::integrations::webdav::handle).layer(crate::http::upload_limits::file_uploads()))
        .route("/_app/immutable/{*asset}", static_files::hashed_assets(&static_dir))
        .fallback_service(static_files::web_app(&static_dir))
        .layer(axum::middleware::from_fn_with_state(state.clone(), request_context::attach_request_context))
        .layer(axum::middleware::from_fn(security_headers::add_security_headers))
        .with_state(state)
}
