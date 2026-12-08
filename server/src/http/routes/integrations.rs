use axum::{routing::get, Router};

use crate::{integrations, AppState};

pub fn routes() -> Router<AppState> {
    Router::new().route("/grammar", get(integrations::grammar::status).post(integrations::grammar::check))
}
