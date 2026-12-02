use std::collections::HashSet;

use super::remote;
use crate::db::sql;
use crate::AppState;

pub async fn forget_deleted(state: &AppState) {
    let cached = tokio::task::spawn_blocking(remote::idle_caches).await.unwrap_or_default();
    if cached.is_empty() {
        return;
    }
    let Ok(linked) = sqlx::query_as::<_, (String,)>(sql("SELECT project_id FROM git_links")).fetch_all(&state.db).await else {
        return;
    };
    let linked: HashSet<String> = linked.into_iter().map(|(project_id,)| project_id).collect();
    let unused: Vec<String> = cached.into_iter().filter(|name| !linked.contains(name)).collect();
    if unused.is_empty() {
        return;
    }
    tracing::info!("Removing {} unused Git caches", unused.len());
    let _ = tokio::task::spawn_blocking(move || unused.iter().for_each(|name| remote::forget_cache(name))).await;
}
