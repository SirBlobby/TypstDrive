use super::intake::read_font;
use super::{library, FontScope};
use crate::admin::site_settings::{load_settings, save_settings};
use crate::db::sql;
use crate::AppState;

const MOVED_KEY: &str = "fonts.drive_fonts_moved";

type DriveFontRow = (String, String, String, Vec<u8>, Option<String>);

async fn drive_font_rows(state: &AppState) -> Vec<DriveFontRow> {
    sqlx::query_as::<_, DriveFontRow>(sql(
        "SELECT id, owner_id, name, data, storage_key FROM files WHERE deleted_at IS NULL \
         AND (LOWER(name) LIKE '%.ttf' OR LOWER(name) LIKE '%.otf' OR LOWER(name) LIKE '%.ttc' OR LOWER(name) LIKE '%.otc')",
    ))
    .fetch_all(&state.db)
    .await
    .unwrap_or_default()
}

async fn move_one(state: &AppState, row: DriveFontRow) -> bool {
    let (file_id, owner_id, name, data, storage_key) = row;
    let Ok(bytes) = state.file_storage.load(data, storage_key.clone()).await else {
        return false;
    };
    let Some(font) = read_font(&name, bytes) else {
        return false;
    };
    let scope = FontScope::Account(owner_id.clone());
    if library::store_fonts(state, &scope, &owner_id, "upload", vec![font]).await.is_err() {
        return false;
    }
    let removed = sqlx::query(sql("DELETE FROM files WHERE id = $1")).bind(&file_id).execute(&state.db).await;
    if removed.is_ok() {
        crate::file_storage::cleanup::remove_unused(state, storage_key.into_iter().collect());
    }
    removed.is_ok()
}

pub async fn move_to_libraries(state: &AppState) {
    let settings = load_settings(state, "fonts.").await;
    if settings.get(MOVED_KEY).is_some_and(|value| value == "true") {
        return;
    }
    let rows = drive_font_rows(state).await;
    let total = rows.len();
    let mut moved = 0;
    for row in rows {
        if move_one(state, row).await {
            moved += 1;
        }
    }
    if moved < total {
        tracing::warn!("Moved {moved} of {total} drive font files into font libraries. The rest are not valid fonts or could not be read, and stay in the drive.");
    } else if total > 0 {
        tracing::info!("Moved {moved} drive font files into font libraries");
    }
    if let Err(error) = save_settings(state, &[(MOVED_KEY, "true".to_string())]).await {
        tracing::warn!("Could not record that drive fonts were moved: {error}");
    }
}
