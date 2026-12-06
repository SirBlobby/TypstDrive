use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use crate::AppState;

const SETTLE_TIME: Duration = Duration::from_secs(3);

fn pending() -> &'static Mutex<HashSet<String>> {
    static PENDING: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    PENDING.get_or_init(|| Mutex::new(HashSet::new()))
}

pub fn library_changed(state: &AppState, account_id: &str) {
    let Ok(mut waiting) = pending().lock() else { return };
    if !waiting.insert(account_id.to_string()) {
        return;
    }
    drop(waiting);
    let state = state.clone();
    let account_id = account_id.to_string();
    tokio::spawn(async move {
        tokio::time::sleep(SETTLE_TIME).await;
        if let Ok(mut waiting) = pending().lock() {
            waiting.remove(&account_id);
        }
        crate::citations::sync::refresh_library_syncs(&state, &account_id).await;
    });
}
