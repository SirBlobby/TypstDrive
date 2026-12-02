use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use tokio::sync::watch;
use yrs::{Doc, Subscription};

use super::LiveTarget;
use crate::cluster::ClusterEvent;
use crate::desktop::devices::DeviceEvent;
use crate::AppState;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct ChangeCounts {
    pub text: u64,
    pub files: u64,
}

static WATCHERS: LazyLock<Mutex<HashMap<LiveTarget, watch::Sender<ChangeCounts>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

fn watchers() -> std::sync::MutexGuard<'static, HashMap<LiveTarget, watch::Sender<ChangeCounts>>> {
    WATCHERS.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub fn subscribe(target: &LiveTarget) -> watch::Receiver<ChangeCounts> {
    let mut watchers = watchers();
    watchers.retain(|_, sender| sender.receiver_count() > 0);
    watchers.entry(target.clone()).or_insert_with(|| watch::channel(ChangeCounts::default()).0).subscribe()
}

fn bump(target: &LiveTarget, change: impl FnOnce(&mut ChangeCounts)) {
    if let Some(sender) = watchers().get(target) {
        sender.send_modify(change);
    }
}

pub fn notify_text(target: &LiveTarget) {
    bump(target, |counts| counts.text = counts.text.wrapping_add(1));
}

pub fn notify_files(target: &LiveTarget) {
    bump(target, |counts| counts.files = counts.files.wrapping_add(1));
}

pub fn notify_device_event(event: &DeviceEvent) {
    if let Some(project_id) = &event.project_id {
        notify_files(&LiveTarget::Project(project_id.clone()));
    }
    if let Some(document_id) = &event.document_id {
        notify_files(&LiveTarget::Document(document_id.clone()));
    }
}

pub fn files_changed(state: &AppState, event: &DeviceEvent) {
    if event.project_id.is_none() && event.document_id.is_none() {
        return;
    }
    notify_device_event(event);
    state.cluster.publish_event(&ClusterEvent::PreviewFilesChanged { event: event.clone() });
}

pub fn watch_room(doc: &Doc, room_id: &str) -> Option<Subscription> {
    let target = LiveTarget::for_room(room_id);
    doc.observe_update_v1(move |_, _| notify_text(&target)).ok()
}
