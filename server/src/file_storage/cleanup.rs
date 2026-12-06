use std::collections::HashSet;
use std::time::Duration;

use crate::db::{sql, sql_owned};
use crate::AppState;

const SETTLE_TIME: Duration = Duration::from_secs(5);
const KEYS_PER_QUERY: usize = 200;

pub enum FileHolder<'a> {
    File(&'a str),
    FolderTree(&'a str),
    Account(&'a str),
}

pub async fn stored_keys(state: &AppState, holder: FileHolder<'_>) -> Vec<String> {
    if !state.file_storage.uses_object_storage() {
        return Vec::new();
    }
    let (query, id, binds) = match holder {
        FileHolder::File(id) => (sql("SELECT storage_key FROM files WHERE id = $1 AND storage_key IS NOT NULL"), id, 1),
        FileHolder::FolderTree(id) => (
            sql("WITH RECURSIVE tree(id) AS ( \
                     SELECT id FROM folders WHERE id = $1 \
                     UNION ALL SELECT f.id FROM folders f INNER JOIN tree ON f.parent_id = tree.id \
                 ) SELECT storage_key FROM files WHERE folder_id IN (SELECT id FROM tree) AND storage_key IS NOT NULL"),
            id,
            1,
        ),
        FileHolder::Account(id) => (
            sql("SELECT storage_key FROM files WHERE owner_id = $1 AND storage_key IS NOT NULL \
                 UNION SELECT ff.storage_key FROM font_files ff INNER JOIN font_families fam ON fam.id = ff.family_id \
                 WHERE fam.account_id = $2 AND ff.storage_key IS NOT NULL"),
            id,
            2,
        ),
    };
    let mut statement = sqlx::query_as::<_, (String,)>(query);
    for _ in 0..binds {
        statement = statement.bind(id);
    }
    statement
        .fetch_all(&state.db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|(key,)| key)
        .collect()
}

async fn keys_in_use(state: &AppState, keys: &[String]) -> Result<HashSet<String>, sqlx::Error> {
    let placeholders = (1..=keys.len()).map(|index| format!("${index}")).collect::<Vec<_>>().join(", ");
    let font_placeholders = (keys.len() + 1..=keys.len() * 2).map(|index| format!("${index}")).collect::<Vec<_>>().join(", ");
    let statement = format!(
        "SELECT storage_key FROM files WHERE storage_key IN ({placeholders}) \
         UNION SELECT storage_key FROM font_files WHERE storage_key IN ({font_placeholders})"
    );
    let mut query = sqlx::query_as::<_, (String,)>(sql_owned(statement));
    for key in keys.iter().chain(keys.iter()) {
        query = query.bind(key);
    }
    Ok(query.fetch_all(&state.db).await?.into_iter().map(|(key,)| key).collect())
}

pub fn remove_unused(state: &AppState, keys: Vec<String>) {
    if keys.is_empty() {
        return;
    }
    let state = state.clone();
    tokio::spawn(async move {
        tokio::time::sleep(SETTLE_TIME).await;
        for batch in keys.chunks(KEYS_PER_QUERY) {
            let in_use = match keys_in_use(&state, batch).await {
                Ok(in_use) => in_use,
                Err(error) => {
                    tracing::warn!("Could not check which deleted files are still used: {error}");
                    return;
                }
            };
            for key in batch.iter().filter(|key| !in_use.contains(*key)) {
                state.file_storage.delete(key).await;
            }
        }
    });
}
