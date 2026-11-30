use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::{Path, State};
use axum::response::{IntoResponse, Response};
use axum_extra::extract::cookie::SignedCookieJar;
use futures_util::{SinkExt, StreamExt};
use tokio::sync::{broadcast, watch};
use tokio::task::JoinHandle;

use crate::compile::handlers::{current_text, failure_diagnostics, CompileResponse};
use crate::compile::render;
use crate::db::sql;
use crate::sharing::access;
use crate::AppState;

const DEBOUNCE: Duration = Duration::from_millis(100);
const BROADCAST_CAPACITY: usize = 16;

pub struct PreviewActorHandle {
    pub notify_tx: watch::Sender<()>,
    pub result_tx: broadcast::Sender<Arc<CompileResponse>>,
    pub latest_result: Arc<Mutex<Option<Arc<CompileResponse>>>>,
    subscriber_count: Arc<AtomicUsize>,
    task: JoinHandle<()>,
}

pub async fn join_actor(
    state: &AppState,
    doc_id: &str,
    owner_id: &str,
) -> (broadcast::Receiver<Arc<CompileResponse>>, Option<Arc<CompileResponse>>) {
    let mut actors = state.preview_actors.lock().await;
    if let Some(actor) = actors.get(doc_id) {
        actor.subscriber_count.fetch_add(1, Ordering::SeqCst);
        let latest = actor.latest_result.lock().unwrap().clone();
        return (actor.result_tx.subscribe(), latest);
    }
    let (notify_tx, notify_rx) = watch::channel(());
    let (result_tx, result_rx) = broadcast::channel(BROADCAST_CAPACITY);
    let count = Arc::new(AtomicUsize::new(1));
    let latest_result = Arc::new(Mutex::new(None::<Arc<CompileResponse>>));
    let task = tokio::spawn(actor_task(
        state.clone(),
        doc_id.to_string(),
        owner_id.to_string(),
        notify_rx,
        result_tx.clone(),
        Arc::clone(&latest_result),
    ));
    actors.insert(
        doc_id.to_string(),
        PreviewActorHandle { notify_tx, result_tx, latest_result, subscriber_count: count, task },
    );
    (result_rx, None)
}

pub async fn leave_actor(state: &AppState, doc_id: &str) {
    let mut actors = state.preview_actors.lock().await;
    let should_remove = if let Some(actor) = actors.get(doc_id) {
        actor.subscriber_count.fetch_sub(1, Ordering::SeqCst) == 1
    } else {
        false
    };
    if should_remove {
        if let Some(actor) = actors.remove(doc_id) {
            actor.task.abort();
        }
    }
}

async fn actor_task(
    state: AppState,
    doc_id: String,
    owner_id: String,
    mut notify_rx: watch::Receiver<()>,
    result_tx: broadcast::Sender<Arc<CompileResponse>>,
    latest_result: Arc<Mutex<Option<Arc<CompileResponse>>>>,
) {
    if let Some(result) = compile_once(&state, &doc_id, &owner_id).await {
        let result = Arc::new(result);
        *latest_result.lock().unwrap() = Some(Arc::clone(&result));
        let _ = result_tx.send(result);
    }
    loop {
        if notify_rx.changed().await.is_err() {
            break;
        }
        tokio::time::sleep(DEBOUNCE).await;
        // Drain changes that arrived during sleep to avoid re-triggering immediately.
        let _ = notify_rx.borrow_and_update();
        if let Some(result) = compile_once(&state, &doc_id, &owner_id).await {
            let result = Arc::new(result);
            *latest_result.lock().unwrap() = Some(Arc::clone(&result));
            let _ = result_tx.send(result);
        }
    }
}

async fn compile_once(
    state: &AppState,
    doc_id: &str,
    owner_id: &str,
) -> Option<CompileResponse> {
    let user_id = Some(owner_id.to_string());
    let Some((document, role)) = access::document_role(state, doc_id, &user_id).await else {
        tracing::warn!("preview compile_once: document_role returned None for {doc_id}");
        return None;
    };
    let text = current_text(state, doc_id).await;
    let files = crate::drive::documents::assets::compile_files(state, &document, role, &user_id).await;
    let package_account =
        crate::packages::imports::reader_account(&document.owner_id, role, &user_id);
    let mut input = crate::compile::latex::document_input(&document, text, files);
    crate::packages::imports::attach_imported(state, &mut input, &package_account).await;
    Some(match render::preview(input).await {
        Ok(preview) => CompileResponse {
            svgs: Some(preview.svgs.into_iter().map(Some).collect()),
            errors: None,
            stats: Some(preview.stats),
            notes: preview.notes,
            page_hashes: None,
        },
        Err(failure) => CompileResponse {
            svgs: None,
            errors: Some(failure_diagnostics(failure)),
            stats: None,
            notes: None,
            page_hashes: None,
        },
    })
}

pub fn project_actor_key(project_id: &str) -> String {
    format!("project:{project_id}")
}

async fn live_text_overrides(state: &AppState, project_id: &str) -> HashMap<String, String> {
    let rows = sqlx::query_as::<_, (String, String)>(sql(
        "SELECT id, path FROM project_files WHERE project_id = $1 AND kind = 'text'",
    ))
    .bind(project_id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let mut overrides = HashMap::new();
    for (file_id, path) in rows {
        let room_id = crate::realtime::live_documents::project_file_room(project_id, &file_id);
        if let Some(text) = crate::realtime::live_documents::live_text(state, &room_id).await {
            overrides.insert(path, text);
        }
    }
    overrides
}

async fn compile_once_project(
    state: &AppState,
    project_id: &str,
    user_id: &Option<String>,
) -> Option<CompileResponse> {
    let Some((project, role)) = access::project_access(state, project_id, user_id).await else {
        tracing::warn!("preview compile_once_project: project_access returned None for {project_id}");
        return None;
    };
    let overrides = live_text_overrides(state, project_id).await;
    let reader = crate::drive::projects::ProjectReader::for_role(role, user_id);
    let input = crate::drive::projects::assemble_project(state, &project, overrides, reader).await;
    Some(match render::preview(input).await {
        Ok(preview) => CompileResponse {
            svgs: Some(preview.svgs.into_iter().map(Some).collect()),
            errors: None,
            stats: Some(preview.stats),
            notes: preview.notes,
            page_hashes: None,
        },
        Err(failure) => CompileResponse {
            svgs: None,
            errors: Some(failure_diagnostics(failure)),
            stats: None,
            notes: None,
            page_hashes: None,
        },
    })
}

async fn project_actor_task(
    state: AppState,
    project_id: String,
    owner_id: String,
    mut notify_rx: watch::Receiver<()>,
    result_tx: broadcast::Sender<Arc<CompileResponse>>,
    latest_result: Arc<Mutex<Option<Arc<CompileResponse>>>>,
) {
    let owner_user_id = Some(owner_id.clone());
    if let Some(result) = compile_once_project(&state, &project_id, &owner_user_id).await {
        let result = Arc::new(result);
        *latest_result.lock().unwrap() = Some(Arc::clone(&result));
        let _ = result_tx.send(result);
    }
    loop {
        if notify_rx.changed().await.is_err() {
            break;
        }
        tokio::time::sleep(DEBOUNCE).await;
        let _ = notify_rx.borrow_and_update();
        if let Some(result) = compile_once_project(&state, &project_id, &owner_user_id).await {
            let result = Arc::new(result);
            *latest_result.lock().unwrap() = Some(Arc::clone(&result));
            let _ = result_tx.send(result);
        }
    }
}

pub async fn join_project_actor(
    state: &AppState,
    project_id: &str,
    owner_id: &str,
) -> (broadcast::Receiver<Arc<CompileResponse>>, Option<Arc<CompileResponse>>) {
    let key = project_actor_key(project_id);
    let mut actors = state.preview_actors.lock().await;
    if let Some(actor) = actors.get(&key) {
        actor.subscriber_count.fetch_add(1, Ordering::SeqCst);
        let latest = actor.latest_result.lock().unwrap().clone();
        return (actor.result_tx.subscribe(), latest);
    }
    let (notify_tx, notify_rx) = watch::channel(());
    let (result_tx, result_rx) = broadcast::channel(BROADCAST_CAPACITY);
    let count = Arc::new(AtomicUsize::new(1));
    let latest_result = Arc::new(Mutex::new(None::<Arc<CompileResponse>>));
    let task = tokio::spawn(project_actor_task(
        state.clone(),
        project_id.to_string(),
        owner_id.to_string(),
        notify_rx,
        result_tx.clone(),
        Arc::clone(&latest_result),
    ));
    actors.insert(key, PreviewActorHandle { notify_tx, result_tx, latest_result, subscriber_count: count, task });
    (result_rx, None)
}

// Subscribe to change notifications from the project actor without receiving compiled results.
// Used by non-owner collaborators who compile with their own role.
// Increments subscriber_count so the actor stays alive while they are connected.
pub async fn join_project_notify(
    state: &AppState,
    project_id: &str,
    owner_id: &str,
) -> watch::Receiver<()> {
    let key = project_actor_key(project_id);
    let mut actors = state.preview_actors.lock().await;
    if let Some(actor) = actors.get(&key) {
        actor.subscriber_count.fetch_add(1, Ordering::SeqCst);
        return actor.notify_tx.subscribe();
    }
    let (notify_tx, notify_rx) = watch::channel(());
    let (result_tx, _) = broadcast::channel::<Arc<CompileResponse>>(BROADCAST_CAPACITY);
    let count = Arc::new(AtomicUsize::new(1));
    let change_rx = notify_tx.subscribe();
    let latest_result = Arc::new(Mutex::new(None::<Arc<CompileResponse>>));
    let task = tokio::spawn(project_actor_task(
        state.clone(),
        project_id.to_string(),
        owner_id.to_string(),
        notify_rx,
        result_tx.clone(),
        Arc::clone(&latest_result),
    ));
    actors.insert(key, PreviewActorHandle { notify_tx, result_tx, latest_result, subscriber_count: count, task });
    change_rx
}

pub async fn leave_project_actor(state: &AppState, project_id: &str) {
    let key = project_actor_key(project_id);
    let mut actors = state.preview_actors.lock().await;
    let should_remove = if let Some(actor) = actors.get(&key) {
        actor.subscriber_count.fetch_sub(1, Ordering::SeqCst) == 1
    } else {
        false
    };
    if should_remove {
        if let Some(actor) = actors.remove(&key) {
            actor.task.abort();
        }
    }
}

pub async fn project_preview_ws_handler(
    ws: axum::extract::ws::WebSocketUpgrade,
    Path(project_id): Path<String>,
    State(state): State<AppState>,
    jar: SignedCookieJar,
) -> Response {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string());
    let Some((project, _role)) = access::project_access(&state, &project_id, &user_id).await else {
        return access::forbidden().into_response();
    };
    let owner_id = project.owner_id.clone();
    let is_owner = user_id.as_deref() == Some(&owner_id);
    // TODO(security): access is not re-verified after upgrade; a revoked session
    // continues to receive updates until disconnection. Same limitation exists in
    // preview_ws_handler. Fix: register session and poll revocation like yjs_handler.
    ws.on_upgrade(move |socket| async move {
        let (mut sender, mut receiver) = socket.split();

        if is_owner {
            // Owner uses the shared actor (compiled with owner credentials and account files).
            let (mut result_rx, latest) = join_project_actor(&state, &project_id, &owner_id).await;
            if let Some(result) = latest {
                if let Ok(json) = serde_json::to_string(&*result) {
                    if sender.send(axum::extract::ws::Message::Text(json.into())).await.is_err() {
                        leave_project_actor(&state, &project_id).await;
                        return;
                    }
                }
            }
            let mut ping_interval = tokio::time::interval(Duration::from_secs(30));
            ping_interval.tick().await;
            loop {
                tokio::select! {
                    msg = receiver.next() => {
                        match msg {
                            Some(Ok(axum::extract::ws::Message::Text(_)))
                            | Some(Ok(axum::extract::ws::Message::Binary(_))) => {
                                if let Ok(actors) = state.preview_actors.try_lock() {
                                    if let Some(actor) = actors.get(&project_actor_key(&project_id)) {
                                        let _ = actor.notify_tx.send(());
                                    }
                                }
                            }
                            None | Some(Ok(axum::extract::ws::Message::Close(_))) => break,
                            _ => {}
                        }
                    }
                    result = result_rx.recv() => {
                        match result {
                            Ok(result) => {
                                if let Ok(json) = serde_json::to_string(&*result) {
                                    if sender
                                        .send(axum::extract::ws::Message::Text(json.into()))
                                        .await
                                        .is_err()
                                    {
                                        break;
                                    }
                                }
                            }
                            Err(broadcast::error::RecvError::Closed) => break,
                            Err(broadcast::error::RecvError::Lagged(_)) => continue,
                        }
                    }
                    _ = ping_interval.tick() => {
                        if sender.send(axum::extract::ws::Message::Ping(Default::default())).await.is_err() {
                            break;
                        }
                    }
                }
            }
            leave_project_actor(&state, &project_id).await;
        } else {
            // Non-owner: compile with their actual role (respects ProjectReader::Collaborator,
            // which excludes the owner's private account files from the compilation).
            // Piggybacks on the owner actor's notify channel for change notifications.
            let mut notify_rx = join_project_notify(&state, &project_id, &owner_id).await;
            if let Some(result) = compile_once_project(&state, &project_id, &user_id).await {
                if let Ok(json) = serde_json::to_string(&result) {
                    let _ = sender.send(axum::extract::ws::Message::Text(json.into())).await;
                }
            }
            // Local watch coalesces rapid force-recompile messages into one debounced compile.
            let (force_tx, mut force_rx) = watch::channel(());
            let mut ping_interval = tokio::time::interval(Duration::from_secs(30));
            ping_interval.tick().await;
            loop {
                tokio::select! {
                    msg = receiver.next() => {
                        match msg {
                            Some(Ok(axum::extract::ws::Message::Text(_)))
                            | Some(Ok(axum::extract::ws::Message::Binary(_))) => {
                                let _ = force_tx.send(());
                            }
                            None | Some(Ok(axum::extract::ws::Message::Close(_))) => break,
                            _ => {}
                        }
                    }
                    Ok(_) = notify_rx.changed() => {
                        tokio::time::sleep(DEBOUNCE).await;
                        let _ = notify_rx.borrow_and_update();
                        let _ = force_rx.borrow_and_update(); // drain simultaneous force request
                        if let Some(result) = compile_once_project(&state, &project_id, &user_id).await {
                            if let Ok(json) = serde_json::to_string(&result) {
                                if sender.send(axum::extract::ws::Message::Text(json.into())).await.is_err() { break; }
                            }
                        }
                    }
                    Ok(_) = force_rx.changed() => {
                        tokio::time::sleep(DEBOUNCE).await;
                        let _ = force_rx.borrow_and_update();
                        let _ = notify_rx.borrow_and_update(); // drain simultaneous owner notification
                        if let Some(result) = compile_once_project(&state, &project_id, &user_id).await {
                            if let Ok(json) = serde_json::to_string(&result) {
                                if sender.send(axum::extract::ws::Message::Text(json.into())).await.is_err() { break; }
                            }
                        }
                    }
                    _ = ping_interval.tick() => {
                        if sender.send(axum::extract::ws::Message::Ping(Default::default())).await.is_err() {
                            break;
                        }
                    }
                }
            }
            leave_project_actor(&state, &project_id).await;
        }
    })
}

pub async fn preview_ws_handler(
    ws: axum::extract::ws::WebSocketUpgrade,
    Path(doc_id): Path<String>,
    State(state): State<AppState>,
    jar: SignedCookieJar,
) -> Response {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string());
    let Some((document, _role)) = access::document_role(&state, &doc_id, &user_id).await else {
        return access::forbidden().into_response();
    };
    let owner_id = document.owner_id.clone();
    ws.on_upgrade(move |socket| async move {
        let (mut sender, mut receiver) = socket.split();
        let (mut result_rx, latest) = join_actor(&state, &doc_id, &owner_id).await;
        if let Some(result) = latest {
            if let Ok(json) = serde_json::to_string(&*result) {
                if sender.send(axum::extract::ws::Message::Text(json.into())).await.is_err() {
                    leave_actor(&state, &doc_id).await;
                    return;
                }
            }
        }
        let mut ping_interval = tokio::time::interval(Duration::from_secs(30));
        ping_interval.tick().await; // consume the immediate first tick
        loop {
            tokio::select! {
                result = result_rx.recv() => {
                    match result {
                        Ok(result) => {
                            if let Ok(json) = serde_json::to_string(&*result) {
                                if sender
                                    .send(axum::extract::ws::Message::Text(json.into()))
                                    .await
                                    .is_err()
                                {
                                    break;
                                }
                            }
                        }
                        Err(broadcast::error::RecvError::Closed) => break,
                        Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    }
                }
                msg = receiver.next() => {
                    match msg {
                        None | Some(Ok(axum::extract::ws::Message::Close(_))) => break,
                        _ => {}
                    }
                }
                _ = ping_interval.tick() => {
                    if sender.send(axum::extract::ws::Message::Ping(Default::default())).await.is_err() {
                        break;
                    }
                }
            }
        }
        leave_actor(&state, &doc_id).await;
    })
}
