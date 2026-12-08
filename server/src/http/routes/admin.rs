use axum::{extract::DefaultBodyLimit, routing::{delete, get, patch, post, put}, Router};

use crate::{accounts, admin, metrics, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/users", get(admin::users::list_users).post(admin::users::create_user))
        .route("/admin/users/{id}", patch(admin::users::update_user).delete(admin::users::delete_user))
        .route("/admin/users/{id}/sessions", delete(admin::users::revoke_user_sessions))
        .route("/admin/users/{id}/temporary-password", post(admin::user_security::issue_temporary_password))
        .route("/admin/users/{id}/two-factor", delete(admin::user_security::reset_two_factor))
        .route("/admin/authentication", get(admin::authentication::get_authentication).put(admin::authentication::update_authentication))
        .route("/admin/branding", put(admin::branding::update_branding))
        .route(
            "/admin/branding/logo",
            put(admin::branding::upload_logo)
                .delete(admin::branding::remove_logo)
                .layer(DefaultBodyLimit::max(accounts::avatars::MAX_UPLOAD_BYTES)),
        )
        .route("/branding", get(admin::branding::public_branding))
        .route("/homepage", get(admin::homepage::public_homepage))
        .route("/admin/homepage", get(admin::homepage::get_settings).put(admin::homepage::update_settings))
        .route("/branding/logo", get(admin::branding::get_logo))
        .route("/admin/email/test", post(admin::authentication::send_test_email))
        .route("/admin/email/appearance", get(admin::email_appearance::get_appearance).put(admin::email_appearance::update_appearance))
        .route("/admin/email/preview", post(admin::email_appearance::preview))
        .route("/admin/audit-log", get(admin::audit::list_entries))
        .route("/admin/server", get(admin::server_info::server_info))
        .route("/admin/performance", get(metrics::handlers::performance))
        .route("/metrics/page-load", post(metrics::handlers::report_page_load))
}
