use axum::{routing::{get, post, put}, Router};

use crate::{integrations, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/grammar", get(integrations::grammar::status).post(integrations::grammar::check))
        .route("/webhooks", get(integrations::webhooks::handlers::list_webhooks).post(integrations::webhooks::handlers::create_webhook))
        .route("/webhooks/{id}", put(integrations::webhooks::handlers::update_webhook).delete(integrations::webhooks::handlers::delete_webhook))
        .route("/webhooks/{id}/test", post(integrations::webhooks::handlers::test_webhook))
        .route("/webhooks/{id}/deliveries", get(integrations::webhooks::handlers::list_deliveries))
}
