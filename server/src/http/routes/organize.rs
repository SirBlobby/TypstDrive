use axum::{routing::{get, put}, Router};

use crate::{drive, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/tags", get(drive::organize::tags::list_tags).post(drive::organize::tags::create_tag))
        .route("/tags/{id}", axum::routing::patch(drive::organize::tags::update_tag).delete(drive::organize::tags::delete_tag))
        .route("/tags/{id}/items/{kind}/{item_id}", put(drive::organize::tags::tag_item).delete(drive::organize::tags::untag_item))
        .route("/recent", get(drive::organize::recent::list_recent).delete(drive::organize::recent::clear_recent))
        .route("/recent/{kind}/{id}", put(drive::organize::recent::record_opened))
        .route("/snippets", get(drive::snippets::list_snippets).post(drive::snippets::create_snippet))
        .route("/snippets/{id}", put(drive::snippets::update_snippet).delete(drive::snippets::delete_snippet))
}
