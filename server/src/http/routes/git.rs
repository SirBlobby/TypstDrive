use axum::{routing::{delete, get, post}, Router};

use crate::{git, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/git-policy", get(git::policy::get_policy).put(git::policy::update_policy))
        .route(
            "/projects/{id}/git",
            get(git::links::link_status)
                .post(git::links::create_link)
                .patch(git::links::update_link)
                .delete(git::links::delete_link),
        )
        .route("/projects/{id}/git/preview", post(git::links::preview_link))
        .route("/projects/{id}/git/host-key", post(git::links::scan_link_host_key))
        .route("/git/policy", get(git::policy::own_policy))
        .route("/git/accounts", get(git::accounts::list_accounts).post(git::accounts::connect_account))
        .route("/git/ssh-key", get(git::ssh::handlers::get_key).post(git::ssh::handlers::create_key).delete(git::ssh::handlers::delete_key))
        .route("/git/accounts/{id}", delete(git::accounts::delete_account))
        .route("/git/preview", post(git::new_project::preview_new_project))
        .route("/git/import", post(git::new_project::import_new_project))
        .route("/projects/{id}/git/changes", get(git::status::list_changes))
        .route("/projects/{id}/git/pull", post(git::pull::pull))
        .route("/projects/{id}/git/push", post(git::push::push))
}
