use std::collections::HashMap;
use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    response::{IntoResponse, Response},
};
use tokio::sync::RwLock;
use yrs::sync::Awareness;
use yrs::updates::decoder::Decode;
use yrs::{Doc, ReadTxn, StateVector, Transact, Update};
use yrs_axum::broadcast::BroadcastGroup;

use crate::realtime::connection::{self, ClientConnection, Ending};
use crate::realtime::presence::PresenceGuard;
use crate::realtime::{relay, rooms};
use crate::sharing::access::{self, AccessRole, Resource};
use crate::sharing::live_sessions::{ConnectionLogin, LiveClient};
use crate::desktop::devices::{notify_devices_of_save, DeviceEvent};
use crate::AppState;
use crate::db::sql;

struct YjsSaveTarget {
    room_id: String,
    row_id: String,
    project_id: Option<String>,
    owner_id: String,
    event: DeviceEvent,
}

struct YjsRoom {
    resource: Resource,
    role: AccessRole,
    save_target: YjsSaveTarget,
}

const AUTOSAVE_INTERVAL_SECONDS: u64 = 5;

fn project_of_room(room_id: &str) -> Option<&str> {
    room_id.strip_prefix("project:")?.split_once(':').map(|(project_id, _)| project_id)
}

async fn resolve_room(state: &AppState, room_id: &str, user_id: &Option<String>) -> Option<YjsRoom> {
    if let Some(rest) = room_id.strip_prefix("project:") {
        let (project_id, file_id) = rest.split_once(':')?;
        let (project, role) = access::project_access(state, project_id, user_id).await?;
        sqlx::query_as::<_, (String,)>(sql("SELECT id FROM project_files WHERE id = $1 AND project_id = $2"))
            .bind(file_id)
            .bind(project_id)
            .fetch_optional(&state.db)
            .await
            .ok()??;

        return Some(YjsRoom {
            resource: Resource::Project(project_id.to_string()),
            role,
            save_target: YjsSaveTarget {
                room_id: room_id.to_string(),
                row_id: file_id.to_string(),
                project_id: Some(project_id.to_string()),
                owner_id: project.owner_id,
                event: DeviceEvent::project(project_id),
            },
        });
    }

    let (document, role) = access::document_role(state, room_id, user_id).await?;
    Some(YjsRoom {
        resource: Resource::Document(room_id.to_string()),
        role,
        save_target: YjsSaveTarget {
            room_id: room_id.to_string(),
            row_id: room_id.to_string(),
            project_id: None,
            owner_id: document.owner_id,
            event: DeviceEvent::document(room_id),
        },
    })
}

async fn initial_content(state: &AppState, target: &YjsSaveTarget) -> Option<Vec<u8>> {
    if target.project_id.is_none() {
        return crate::drive::documents::stored_content(state, &target.row_id).await;
    }
    sqlx::query_as::<_, (Option<Vec<u8>>,)>(sql("SELECT content FROM project_files WHERE id = $1"))
        .bind(&target.row_id)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten()
        .and_then(|(content,)| content)
}

async fn save_content(state: &AppState, target: &YjsSaveTarget, content: &[u8]) -> bool {
    let query = if target.project_id.is_some() {
        "UPDATE project_files SET content = $1, updated_at = $2 WHERE id = $3"
    } else {
        "UPDATE documents SET content = $1, updated_at = $2 WHERE id = $3"
    };
    let result = sqlx::query(sql(query))
        .bind(content.to_vec())
        .bind(crate::db::timestamp_now())
        .bind(&target.row_id)
        .execute(&state.db)
        .await;
    if result.is_err() {
        return false;
    }

    let editor = crate::drive::activity::live_editor(&target.room_id);
    match &target.project_id {
        Some(project_id) => crate::drive::activity::mark_project_edited(state, project_id, editor.as_deref()).await,
        None => crate::drive::activity::mark_document_edited(state, &target.row_id, editor.as_deref()).await,
    }
    notify_devices_of_save(state, &target.owner_id, target.event.clone()).await;
    true
}

async fn encoded_content(awareness: &RwLock<Awareness>) -> Vec<u8> {
    awareness.read().await.doc().transact().encode_state_as_update_v1(&StateVector::default())
}

async fn changed_content(awareness: &RwLock<Awareness>, saved_content: &[u8]) -> Option<Vec<u8>> {
    let content = encoded_content(awareness).await;
    (content != saved_content).then_some(content)
}

fn spawn_autosave(state: AppState, awareness: Arc<RwLock<Awareness>>, target: YjsSaveTarget) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(AUTOSAVE_INTERVAL_SECONDS));
        let mut saved_content = encoded_content(&awareness).await;
        loop {
            interval.tick().await;
            match changed_content(&awareness, &saved_content).await {
                Some(content) => {
                    if save_content(&state, &target, &content).await {
                        saved_content = content;
                    }
                }
                None => {
                    if rooms::close_if_idle(&state, &target.room_id).await {
                        break;
                    }
                }
            }
        }
    });
}

async fn join_room(state: &AppState, room_id: &str, save_target: YjsSaveTarget) -> Arc<BroadcastGroup> {
    if let Some(broadcast) = rooms::join_existing(state, room_id).await {
        return broadcast;
    }

    let ydoc = Doc::new();
    if let Some(content) = initial_content(state, &save_target).await {
        if let Ok(update) = Update::decode_v1(&content) {
            ydoc.transact_mut().apply_update(update);
        }
    }

    let awareness = Arc::new(RwLock::new(Awareness::new(ydoc)));
    let (broadcast, created) = rooms::join_or_create(state, room_id, awareness.clone()).await;
    if created {
        relay::request_missing_updates(state, room_id, &awareness).await;
        spawn_autosave(state.clone(), awareness, save_target);
    }
    broadcast
}

pub async fn yjs_handler(
    ws: axum::extract::ws::WebSocketUpgrade,
    Path(room_id): Path<String>,
    Query(params): Query<HashMap<String, String>>,
    State(state): State<AppState>,
    jar: axum_extra::extract::cookie::SignedCookieJar,
    login: ConnectionLogin,
) -> Response {
    let (user_id, device_token_id) = crate::desktop::socket_user(&state, &jar, &params).await;

    let YjsRoom { resource, role, save_target } = match resolve_room(&state, &room_id, &user_id).await {
        Some(room) => room,
        None => return access::forbidden().into_response(),
    };
    let username = match &user_id {
        Some(id) => crate::accounts::lookup::user_by_id(&state, id).await.ok().flatten().map(|user| user.username),
        None => None,
    };

    ws.on_upgrade(move |socket| async move {
        let bcast = join_room(&state, &room_id, save_target).await;
        let client = LiveClient {
            user_id: user_id.clone(),
            device_token_id,
            login_session_id: login.session_id,
            grants: login.grants,
            can_edit: role.can_edit(),
        };
        let session = access::register_session(&state, resource, client).await;

        let client_connection = ClientConnection {
            state: state.clone(),
            room_id: room_id.clone(),
            user_id: user_id.clone(),
            read_only: !role.can_edit(),
            presence: PresenceGuard::new(user_id.clone(), username),
        };
        let served = connection::serve(socket, bcast, client_connection, session.revoked).await;
        if let Ending::Revoked = served.ending {
            tracing::info!("revoked collaboration socket for {room_id}");
        }

        access::unregister_session(&state, &session.resource, session.session_id).await;

        if let Some(editor_id) = user_id.as_deref().filter(|_| served.edited) {
            match project_of_room(&room_id) {
                Some(project_id) => crate::drive::projects::versions::save_when_leaving(&state, project_id, editor_id).await,
                None => crate::drive::documents::versions::save_when_leaving(&state, &room_id, editor_id).await,
            }
        }
        rooms::leave(&state, &room_id).await;
    })
}
