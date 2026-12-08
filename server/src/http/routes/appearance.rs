use axum::{routing::{get, post, put}, Router};

use crate::{themes, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/themes", post(themes::admin::create_site_theme))
        .route("/admin/themes/{id}", put(themes::admin::update_site_theme).delete(themes::admin::delete_site_theme))
        .route("/admin/theme-policy", get(themes::policy::get_policy).put(themes::policy::update_policy))
        .route("/themes", get(themes::personal::list_themes).post(themes::personal::create_theme))
        .route("/themes/{id}", put(themes::personal::update_theme).delete(themes::personal::delete_theme))
}
