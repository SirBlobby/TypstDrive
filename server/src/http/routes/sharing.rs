use axum::{routing::{delete, get, post}, Router};

use crate::{sharing, AppState};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/people-policy", get(sharing::people_policy::get_policy).put(sharing::people_policy::update_policy))
        .route("/admin/public-links", get(sharing::public_links::admin::overview))
        .route("/admin/public-links/policy", get(sharing::public_links::policy::get_policy).put(sharing::public_links::policy::update_policy))
        .route("/admin/public-links/{id}", delete(sharing::public_links::admin::delete_link))
        .route("/share-links/{kind}/{id}", get(sharing::links::link_status).put(sharing::links::update_link))
        .route("/share-links/{kind}/{id}/unlock", post(sharing::links::unlock_link))
        .route("/public-links", get(sharing::public_links::manage::list_own_links))
        .route("/public-links/{slug}/slides", get(sharing::public_links::presentation::audience_slides))
        .route("/public-links/{slug}/speaker", get(sharing::public_links::presentation::speaker_slides))
        .route("/public-links/{slug}/speaker/unlock", post(sharing::public_links::presentation::unlock_speaker))
        .route(
            "/public-links/{kind}/{id}",
            get(sharing::public_links::manage::get_item_link)
                .put(sharing::public_links::manage::save_item_link)
                .delete(sharing::public_links::manage::delete_item_link),
        )
        .route("/transfers", get(sharing::ownership::list_transfers).post(sharing::ownership::request_transfer))
        .route("/transfers/{id}", delete(sharing::ownership::cancel_transfer))
        .route("/transfers/{id}/accept", post(sharing::ownership::accept_transfer))
        .route("/share-info/{kind}/{id}", get(sharing::ownership::share_info))
        .route("/folders/{id}/collaborators", get(sharing::members::list_folder_collaborators))
        .route("/folders/{id}/collaborators/{collab_id}", delete(sharing::members::remove_folder_collaborator))
        .route("/folders/{id}/invite", post(sharing::members::invite_folder_collaborator))
        .route("/people/suggestions", get(sharing::people::suggestions))
        .route("/docs/{id}/collaborators", get(sharing::members::list_document_collaborators))
        .route("/docs/{id}/collaborators/{collab_id}", delete(sharing::members::remove_document_collaborator))
        .route("/docs/{id}/invite", post(sharing::members::invite_document_collaborator))
        .route("/projects/{id}/collaborators", get(sharing::members::list_project_collaborators))
        .route("/projects/{id}/collaborators/{collab_id}", delete(sharing::members::remove_project_collaborator))
        .route("/projects/{id}/invite", post(sharing::members::invite_project_collaborator))
}
