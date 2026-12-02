use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, Weak};

use tokio::sync::watch;
use tokio::task::AbortHandle;

use super::compile_loop::CompileLoop;
use super::inputs::Drafts;
use super::pages::PageEntry;
use super::{LiveTarget, Viewer};
use crate::compile::compiler::{CompiledDocument, DocumentStats};
use crate::compile::handlers::Diagnostic;
use crate::compile::speaker_notes::Note;
use crate::AppState;

pub struct Snapshot {
    pub version: u64,
    pub pages_version: u64,
    pub entrypoint: String,
    pub pages: Arc<Vec<Arc<PageEntry>>>,
    pub stats: Option<DocumentStats>,
    pub notes: Option<Vec<Option<Note>>>,
    pub errors: Vec<Diagnostic>,
    pub compiled: Option<Arc<CompiledDocument>>,
}

#[derive(Clone)]
pub enum PreviewState {
    Starting,
    Ready(Arc<Snapshot>),
    AccessChanged,
}

pub struct CompileSession {
    states: watch::Receiver<PreviewState>,
    drafts: watch::Sender<Option<Drafts>>,
    task: AbortHandle,
}

impl Drop for CompileSession {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl CompileSession {
    pub fn subscribe(&self) -> watch::Receiver<PreviewState> {
        let mut receiver = self.states.clone();
        receiver.mark_changed();
        receiver
    }

    pub fn set_drafts(&self, drafts: Drafts) {
        self.drafts.send_replace(Some(drafts));
    }
}

static SHARED_SESSIONS: LazyLock<Mutex<HashMap<String, Weak<CompileSession>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn shared(state: &AppState, target: &LiveTarget, viewer: &Viewer) -> Arc<CompileSession> {
    let key = format!("{}|{}", target.key(), viewer.group());
    let mut sessions = SHARED_SESSIONS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(existing) = sessions.get(&key).and_then(Weak::upgrade) {
        return existing;
    }
    sessions.retain(|_, session| session.strong_count() > 0);
    let session = Arc::new(start(state, target, viewer, None));
    sessions.insert(key, Arc::downgrade(&session));
    session
}

pub fn private(state: &AppState, target: &LiveTarget, viewer: &Viewer, drafts: Drafts) -> Arc<CompileSession> {
    Arc::new(start(state, target, viewer, Some(drafts)))
}

fn start(state: &AppState, target: &LiveTarget, viewer: &Viewer, drafts: Option<Drafts>) -> CompileSession {
    let (states_sender, states) = watch::channel(PreviewState::Starting);
    let (drafts_sender, drafts_receiver) = watch::channel(drafts);
    let compile_loop = CompileLoop::new(state, target, viewer, states_sender, drafts_receiver);
    let task = tokio::spawn(compile_loop.run()).abort_handle();
    CompileSession { states, drafts: drafts_sender, task }
}
