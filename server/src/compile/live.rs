use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use axum::extract::{Path, State};
use axum::response::{IntoResponse, Response};
use axum_extra::extract::cookie::SignedCookieJar;
use tokio::sync::{broadcast, watch};
use tokio::task::JoinHandle;

use crate::compile::handlers::{current_text, failure_diagnostics, CompileResponse};
use crate::compile::render;
use crate::sharing::access;
use crate::AppState;

const DEBOUNCE: Duration = Duration::from_millis(100);
const BROADCAST_CAPACITY: usize = 16;

pub struct PreviewActorHandle {
    pub notify_tx: watch::Sender<()>,
    pub result_tx: broadcast::Sender<Arc<CompileResponse>>,
    subscriber_count: Arc<AtomicUsize>,
    task: JoinHandle<()>,
}
