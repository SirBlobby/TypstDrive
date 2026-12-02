use std::collections::HashMap;

use axum::extract::ws::WebSocketUpgrade;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum_extra::extract::cookie::SignedCookieJar;

use super::connection_limits::ConnectionSlot;
use super::{socket, LiveTarget, Viewer};
use crate::accounts::client_info::ClientInfo;
use crate::desktop::socket_user;
use crate::sharing::access::{self, AccessRole};
use crate::sharing::live_sessions::{ConnectionLogin, LiveClient};
use crate::AppState;

const MAX_CLIENT_MESSAGE_BYTES: usize = 8 * 1024 * 1024;

pub async fn document_preview(
    ws: WebSocketUpgrade,
    Path(document_id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
    State(state): State<AppState>,
    jar: SignedCookieJar,
    login: ConnectionLogin,
    client: ClientInfo,
) -> Response {
    let (user_id, device_token_id) = socket_user(&state, &jar, &params).await;
    let role = access::document_role(&state, &document_id, &user_id).await.map(|(_, role)| role);
    open(ws, state, LiveTarget::Document(document_id), user_id, device_token_id, role, login, &client)
}

pub async fn project_preview(
    ws: WebSocketUpgrade,
    Path(project_id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
    State(state): State<AppState>,
    jar: SignedCookieJar,
    login: ConnectionLogin,
    client: ClientInfo,
) -> Response {
    let (user_id, device_token_id) = socket_user(&state, &jar, &params).await;
    let role = access::project_access(&state, &project_id, &user_id).await.map(|(_, role)| role);
    open(ws, state, LiveTarget::Project(project_id), user_id, device_token_id, role, login, &client)
}

#[allow(clippy::too_many_arguments)]
fn open(
    ws: WebSocketUpgrade,
    state: AppState,
    target: LiveTarget,
    user_id: Option<String>,
    device_token_id: Option<String>,
    role: Option<AccessRole>,
    login: ConnectionLogin,
    client: &ClientInfo,
) -> Response {
    let Some(role) = role else {
        return access::forbidden().into_response();
    };
    let compile_owner = match &user_id {
        Some(user_id) => format!("user:{user_id}"),
        None => format!("address:{}", crate::accounts::login_guard::address_group(&client.ip_address)),
    };
    let Some(slot) = ConnectionSlot::acquire(&compile_owner, user_id.is_some()) else {
        return (StatusCode::TOO_MANY_REQUESTS, "Too many open previews").into_response();
    };
    let live_client = LiveClient {
        user_id: user_id.clone(),
        device_token_id,
        login_session_id: login.session_id,
        grants: login.grants.clone(),
        can_edit: role.can_edit(),
    };
    let viewer = Viewer { user_id, role, grants: login.grants, compile_owner };
    ws.max_message_size(MAX_CLIENT_MESSAGE_BYTES).on_upgrade(move |websocket| async move {
        let session = access::register_session(&state, target.resource(), live_client).await;
        socket::run(websocket, state.clone(), target, viewer, slot, session.revoked).await;
        access::unregister_session(&state, &session.resource, session.session_id).await;
    })
}
