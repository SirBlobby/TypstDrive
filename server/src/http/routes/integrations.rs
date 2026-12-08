use axum::{routing::{get, post, put}, Router};

use crate::{integrations, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/grammar", get(integrations::grammar::status).post(integrations::grammar::check))
        .route("/backups", get(integrations::backups::list_targets).post(integrations::backups::create_target))
        .route("/backups/{id}", put(integrations::backups::update_target).delete(integrations::backups::delete_target))
        .route("/backups/{id}/run", post(integrations::backups::run_now))
        .route("/app-passwords", get(integrations::webdav::app_passwords::list).post(integrations::webdav::app_passwords::create))
        .route("/app-passwords/{id}", axum::routing::delete(integrations::webdav::app_passwords::revoke))
        .route("/webhooks", get(integrations::webhooks::handlers::list_webhooks).post(integrations::webhooks::handlers::create_webhook))
        .route("/webhooks/{id}", put(integrations::webhooks::handlers::update_webhook).delete(integrations::webhooks::handlers::delete_webhook))
        .route("/webhooks/{id}/test", post(integrations::webhooks::handlers::test_webhook))
        .route("/webhooks/{id}/deliveries", get(integrations::webhooks::handlers::list_deliveries))
}
