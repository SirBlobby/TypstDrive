use std::collections::{HashMap, HashSet};
use std::convert::Infallible;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use tokio::sync::oneshot;

use crate::accounts::sessions::{self, ActiveSession};
use crate::cluster::ClusterEvent;
use crate::db::sql;
use crate::sharing::access::{current_role, Resource};
use crate::sharing::links;
use crate::AppState;

const RECHECK_INTERVAL: Duration = Duration::from_secs(60);

pub struct ConnectionLogin {
    pub user_id: Option<String>,
    pub session_id: Option<String>,
    pub grants: Vec<String>,
}

impl FromRequestParts<AppState> for ConnectionLogin {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let session = parts.extensions.get::<ActiveSession>().cloned();
        Ok(Self {
            user_id: session.as_ref().map(|session| session.user_id.clone()),
            session_id: session.map(|session| session.session_id),
            grants: links::grants_from_headers(&state.key, &parts.headers),
        })
    }
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct LiveClient {
    pub user_id: Option<String>,
    pub device_token_id: Option<String>,
    pub login_session_id: Option<String>,
    pub grants: Vec<String>,
    pub can_edit: bool,
}

pub struct LiveSession {
    id: u64,
    client: LiveClient,
    revoke: Option<oneshot::Sender<()>>,
}

impl LiveSession {
    fn revoke(&mut self) {
        if let Some(sender) = self.revoke.take() {
            let _ = sender.send(());
        }
    }
}

pub type LiveSessions = HashMap<Resource, Vec<LiveSession>>;

pub struct SessionHandle {
    pub resource: Resource,
    pub session_id: u64,
    pub revoked: oneshot::Receiver<()>,
}

static NEXT_SESSION_ID: AtomicU64 = AtomicU64::new(1);

pub async fn register_session(state: &AppState, resource: Resource, client: LiveClient) -> SessionHandle {
    let session_id = NEXT_SESSION_ID.fetch_add(1, Ordering::Relaxed);
    let (sender, receiver) = oneshot::channel();
    let mut sessions = state.live_sessions.lock().await;
    sessions.entry(resource.clone()).or_default().push(LiveSession { id: session_id, client, revoke: Some(sender) });
    SessionHandle { resource, session_id, revoked: receiver }
}

pub async fn unregister_session(state: &AppState, resource: &Resource, session_id: u64) {
    let mut sessions = state.live_sessions.lock().await;
    if let Some(list) = sessions.get_mut(resource) {
        list.retain(|session| session.id != session_id);
        if list.is_empty() {
            sessions.remove(resource);
        }
    }
}

pub async fn revalidate_resource(state: &AppState, resource: Resource) {
    let event = match &resource {
        Resource::Document(id) => ClusterEvent::RevalidateDocument { document_id: id.clone() },
        Resource::Project(id) => ClusterEvent::RevalidateProject { project_id: id.clone() },
    };
    state.cluster.publish_event(&event);
    revalidate_local(state, resource).await;
}

pub async fn revalidate_local(state: &AppState, resource: Resource) {
    let clients: HashSet<LiveClient> = {
        let sessions = state.live_sessions.lock().await;
        match sessions.get(&resource) {
            Some(list) => list.iter().map(|session| session.client.clone()).collect(),
            None => return,
        }
    };

    let mut stale_clients = HashSet::new();
    for client in clients {
        let role = links::with_grants(client.grants.clone(), current_role(state, &resource, &client.user_id)).await;
        if role.is_none_or(|role| role.can_edit() != client.can_edit) {
            stale_clients.insert(client);
        }
    }

    revoke_matching(state, |key, client| key == &resource && stale_clients.contains(client)).await;
}

pub async fn revoke_user_sessions(state: &AppState, user_id: &str) {
    state.cluster.publish_event(&ClusterEvent::RevokeUser { user_id: user_id.to_string() });
    revoke_user_sessions_local(state, user_id).await;
}

pub async fn revoke_user_sessions_local(state: &AppState, user_id: &str) {
    revoke_matching(state, |_, client| client.user_id.as_deref() == Some(user_id)).await;
}

pub async fn revoke_device_sessions(state: &AppState, device_token_id: &str) {
    state.cluster.publish_event(&ClusterEvent::RevokeDevice { device_token_id: device_token_id.to_string() });
    revoke_device_sessions_local(state, device_token_id).await;
}

pub async fn revoke_device_sessions_local(state: &AppState, device_token_id: &str) {
    revoke_matching(state, |_, client| client.device_token_id.as_deref() == Some(device_token_id)).await;
}

pub async fn revoke_login(state: &AppState, login_session_id: &str) {
    state.cluster.publish_event(&ClusterEvent::RevokeLogin { login_session_id: login_session_id.to_string() });
    revoke_login_local(state, login_session_id).await;
}

pub async fn revoke_login_local(state: &AppState, login_session_id: &str) {
    revoke_matching(state, |_, client| client.login_session_id.as_deref() == Some(login_session_id)).await;
}

async fn revoke_matching(state: &AppState, should_revoke: impl Fn(&Resource, &LiveClient) -> bool) {
    let mut sessions = state.live_sessions.lock().await;
    for (resource, list) in sessions.iter_mut() {
        for session in list.iter_mut() {
            if should_revoke(resource, &session.client) {
                session.revoke();
            }
        }
        list.retain(|session| session.revoke.is_some());
    }
    sessions.retain(|_, list| !list.is_empty());
}

async fn open_resources_and_logins(state: &AppState) -> (Vec<Resource>, HashSet<String>) {
    let sessions = state.live_sessions.lock().await;
    let logins = sessions.values().flatten().filter_map(|session| session.client.login_session_id.clone()).collect();
    (sessions.keys().cloned().collect(), logins)
}

async fn recheck_open_connections(state: &AppState) {
    if sqlx::query(sql("SELECT 1")).execute(&state.db).await.is_err() {
        return;
    }
    let (resources, logins) = open_resources_and_logins(state).await;
    for login_session_id in logins {
        if matches!(sessions::is_active(state, &login_session_id).await, Ok(false)) {
            revoke_login_local(state, &login_session_id).await;
        }
    }
    for resource in resources {
        revalidate_local(state, resource).await;
    }
}

pub fn spawn_rechecks(state: AppState) {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(RECHECK_INTERVAL).await;
            recheck_open_connections(&state).await;
        }
    });
}
