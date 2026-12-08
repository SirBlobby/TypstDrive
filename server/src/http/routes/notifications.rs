use axum::{routing::{get, post, put}, Router};

use crate::{notifications, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/notifications", get(notifications::handlers::list_notifications))
        .route("/notifications/unread", get(notifications::handlers::unread))
        .route("/notifications/read", post(notifications::handlers::mark_read))
        .route("/notifications/settings", get(notifications::settings::get_settings).put(notifications::settings::update_settings))
        .route("/notifications/muted/{kind}/{id}", put(notifications::settings::mute).delete(notifications::settings::unmute).get(notifications::settings::get_muted))
        .route("/mentionable/{kind}/{id}", get(notifications::comments::mentionable_people))
}
