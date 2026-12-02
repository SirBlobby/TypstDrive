use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket};
use futures_util::stream::SplitSink;
use futures_util::{SinkExt, StreamExt};
use tokio::sync::{oneshot, watch};

use super::inputs::Drafts;
use super::connection_limits::ConnectionSlot;
use super::messages::{ClientMessage, ServerMessage};
use super::pages::HeldPages;
use super::session::{self, CompileSession, PreviewState, Snapshot};
use super::{changes, LiveTarget, Viewer};
use crate::compile::compiler::CompiledDocument;
use crate::compile::page_marks::{self, MarkRequest};
use crate::compile::page_text::{self, SelectionBox};
use crate::compile::positions::{self, Caret};
use crate::AppState;

const PING_INTERVAL: Duration = Duration::from_secs(30);

struct Cursor {
    path: Option<String>,
    offset: usize,
    anchor: usize,
}

type Sender = SplitSink<WebSocket, Message>;

struct Connection {
    state: AppState,
    target: LiveTarget,
    viewer: Viewer,
    slot: ConnectionSlot,
    session: Arc<CompileSession>,
    has_drafts: bool,
    states: watch::Receiver<PreviewState>,
    held: HeldPages,
    visible: Vec<usize>,
    cursor: Option<Cursor>,
    marks: Vec<MarkRequest>,
    sent_version: u64,
    sent_pages_version: u64,
}

pub async fn run(socket: WebSocket, state: AppState, target: LiveTarget, viewer: Viewer, slot: ConnectionSlot, mut revoked: oneshot::Receiver<()>) {
    let (mut sender, mut receiver) = socket.split();
    let session = session::shared(&state, &target, &viewer);
    let states = session.subscribe();
    let mut connection = Connection {
        state,
        target,
        viewer,
        slot,
        session,
        has_drafts: false,
        states,
        held: HeldPages::default(),
        visible: Vec::new(),
        cursor: None,
        marks: Vec::new(),
        sent_version: 0,
        sent_pages_version: 0,
    };
    let mut ping = tokio::time::interval(PING_INTERVAL);
    ping.tick().await;

    loop {
        tokio::select! {
            changed = connection.states.changed() => {
                if changed.is_err() || !connection.deliver(&mut sender).await {
                    break;
                }
            }
            message = receiver.next() => match message {
                Some(Ok(Message::Text(text))) => {
                    if !connection.handle(text.as_str(), &mut sender).await {
                        break;
                    }
                }
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                Some(Ok(_)) => {}
            },
            _ = ping.tick() => {
                if sender.send(Message::Ping(Default::default())).await.is_err() {
                    break;
                }
            }
            _ = &mut revoked => break,
        }
    }
    let _ = sender.close().await;
}

async fn send(sender: &mut Sender, message: ServerMessage<'_>) -> bool {
    match message.to_text() {
        Some(text) => sender.send(Message::Text(text.into())).await.is_ok(),
        None => true,
    }
}

async fn locate<T, F>(slot: &ConnectionSlot, snapshot: &Arc<Snapshot>, path: Option<String>, find: F) -> Option<T>
where
    T: Send + 'static,
    F: FnOnce(&CompiledDocument, String) -> T + Send + 'static,
{
    let compiled = snapshot.compiled.clone()?;
    let path = path.unwrap_or_else(|| snapshot.entrypoint.clone());
    let permit = slot.lookup().await?;
    tokio::task::spawn_blocking(move || {
        let found = find(compiled.as_ref(), path);
        drop(permit);
        found
    })
    .await
    .ok()
}

impl Connection {
    fn current(&self) -> Option<Arc<Snapshot>> {
        match &*self.states.borrow() {
            PreviewState::Ready(snapshot) => Some(snapshot.clone()),
            _ => None,
        }
    }

    async fn deliver(&mut self, sender: &mut Sender) -> bool {
        let snapshot = match self.states.borrow_and_update().clone() {
            PreviewState::Starting => return true,
            PreviewState::AccessChanged => return false,
            PreviewState::Ready(snapshot) => snapshot,
        };
        if snapshot.version == self.sent_version {
            return true;
        }
        let (caret, selection) = self.cursor_in(&snapshot).await;
        self.sent_version = snapshot.version;
        let pages_changed = snapshot.pages_version != self.sent_pages_version;
        self.sent_pages_version = snapshot.pages_version;
        let delivery = pages_changed.then(|| self.held.deliver(&snapshot.pages, &self.visible));
        let (hashes, visible, remaining) = match delivery {
            Some(delivery) => (Some(delivery.hashes), delivery.visible, delivery.remaining),
            None => (None, Default::default(), Default::default()),
        };
        let update = ServerMessage::Update {
            version: snapshot.version,
            entrypoint: &snapshot.entrypoint,
            hashes,
            pages: visible,
            stats: snapshot.stats.as_ref(),
            notes: snapshot.notes.as_ref(),
            errors: &snapshot.errors,
            caret,
            selection,
        };
        if !send(sender, update).await {
            return false;
        }
        if !remaining.is_empty() && !send(sender, ServerMessage::More { version: snapshot.version, pages: remaining }).await {
            return false;
        }
        self.send_marks(&snapshot, sender).await
    }

    async fn send_marks(&self, snapshot: &Arc<Snapshot>, sender: &mut Sender) -> bool {
        if self.marks.is_empty() {
            return true;
        }
        let requests = self.marks.clone();
        let found = locate(&self.slot, snapshot, None, move |compiled, entrypoint| page_marks::mark_positions(compiled, &entrypoint, requests)).await;
        match found {
            Some(marks) => send(sender, ServerMessage::Marks { marks }).await,
            None => true,
        }
    }

    async fn cursor_in(&self, snapshot: &Arc<Snapshot>) -> (Option<Caret>, Vec<SelectionBox>) {
        let Some(cursor) = self.cursor.as_ref() else {
            return (None, Vec::new());
        };
        let (offset, anchor) = (cursor.offset, cursor.anchor);
        locate(&self.slot, snapshot, cursor.path.clone(), move |compiled, path| {
            let caret = positions::caret(&compiled.world, &compiled.document, &path, offset);
            let selection = if anchor == offset {
                Vec::new()
            } else {
                page_text::selection_boxes(&compiled.world, &compiled.document, &path, anchor.min(offset), anchor.max(offset))
            };
            (caret, selection)
        })
        .await
        .unwrap_or_default()
    }

    async fn move_cursor(&mut self, cursor: Option<Cursor>, edited: bool, sender: &mut Sender) -> bool {
        self.cursor = cursor;
        let Some(snapshot) = self.current().filter(|_| self.cursor.is_some()) else {
            return true;
        };
        let (caret, selection) = self.cursor_in(&snapshot).await;
        if caret.is_none() && edited {
            return true;
        }
        send(sender, ServerMessage::Caret { caret, selection }).await
    }

    async fn handle(&mut self, text: &str, sender: &mut Sender) -> bool {
        let Ok(message) = serde_json::from_str::<ClientMessage>(text) else {
            return true;
        };
        match message {
            ClientMessage::Known { hashes } => self.held.remember(hashes),
            ClientMessage::Viewport { pages } => self.visible = pages,
            ClientMessage::Drafts { files } => self.change_drafts(files),
            ClientMessage::Refresh => {
                if self.viewer.role.can_edit() {
                    changes::files_changed(&self.state, &self.target.device_event());
                }
            }
            ClientMessage::Jump { seq, path, offset } => {
                let positions = self
                    .locate_current(path, move |compiled, path| positions::cursor_positions(&compiled.world, &compiled.document, &path, offset))
                    .await
                    .unwrap_or_default();
                return send(sender, ServerMessage::Jump { seq, positions }).await;
            }
            ClientMessage::Cursor { path, offset, anchor, edited } => {
                let cursor = offset.map(|offset| Cursor { path, offset, anchor: anchor.unwrap_or(offset) });
                return self.move_cursor(cursor, edited, sender).await;
            }
            ClientMessage::Marks { mut marks } => {
                marks.truncate(page_marks::MAX_MARKS);
                self.marks = marks;
                if let Some(snapshot) = self.current() {
                    return self.send_marks(&snapshot, sender).await;
                }
            }
            ClientMessage::Click { seq, page, x, y, search } => {
                let target = self
                    .locate_current(None, move |compiled, _| match search {
                        Some(search) => positions::click_target_near(&compiled.world, &compiled.document, page, x, y, search),
                        None => positions::click_target(&compiled.world, &compiled.document, page, x, y),
                    })
                    .await
                    .flatten();
                return send(sender, ServerMessage::Click { seq, target }).await;
            }
        }
        true
    }

    async fn locate_current<T, F>(&self, path: Option<String>, find: F) -> Option<T>
    where
        T: Send + 'static,
        F: FnOnce(&CompiledDocument, String) -> T + Send + 'static,
    {
        locate(&self.slot, &self.current()?, path, find).await
    }

    fn change_drafts(&mut self, files: Option<Drafts>) {
        if !self.viewer.role.can_edit() {
            return;
        }
        match (files.filter(|files| !files.is_empty()), self.has_drafts) {
            (Some(files), true) => self.session.set_drafts(files),
            (Some(files), false) => {
                self.has_drafts = true;
                self.switch_to(session::private(&self.state, &self.target, &self.viewer, files));
            }
            (None, true) => {
                self.has_drafts = false;
                self.switch_to(session::shared(&self.state, &self.target, &self.viewer));
            }
            (None, false) => {}
        }
    }

    fn switch_to(&mut self, session: Arc<CompileSession>) {
        self.states = session.subscribe();
        self.session = session;
        self.sent_version = 0;
        self.sent_pages_version = 0;
    }
}
