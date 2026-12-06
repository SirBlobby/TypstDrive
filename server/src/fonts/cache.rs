use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use super::{extension_of, FontScope, COMPILE_FOLDER};
use crate::db::sql;
use crate::AppState;

const MAX_CACHED_LIBRARIES: usize = 64;

static LIBRARY_VERSION: AtomicU64 = AtomicU64::new(0);

pub fn library_version() -> u64 {
    LIBRARY_VERSION.load(Ordering::SeqCst)
}

pub fn libraries_changed() {
    LIBRARY_VERSION.fetch_add(1, Ordering::SeqCst);
}

#[derive(Clone)]
pub struct CachedFont {
    pub file_id: String,
    pub family: String,
    pub file_name: String,
    pub weight: i64,
    pub style: String,
    pub data: Arc<Vec<u8>>,
}

impl CachedFont {
    pub fn compile_file_name(&self) -> String {
        format!("{}{}", self.file_id, extension_of(&self.file_name))
    }

    pub fn compile_path(&self) -> String {
        format!("{COMPILE_FOLDER}{}", self.compile_file_name())
    }

    pub fn is_italic(&self) -> bool {
        self.style != "normal"
    }
}

struct CachedLibrary {
    signature: String,
    fonts: Arc<Vec<CachedFont>>,
}

fn missing_files() -> &'static Mutex<HashSet<String>> {
    static MISSING: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    MISSING.get_or_init(|| Mutex::new(HashSet::new()))
}

pub fn is_missing(file_id: &str) -> bool {
    missing_files().lock().is_ok_and(|missing| missing.contains(file_id))
}

fn note_missing(file_id: &str, found: bool) {
    if let Ok(mut missing) = missing_files().lock() {
        if found {
            missing.remove(file_id);
        } else {
            missing.insert(file_id.to_string());
        }
    }
}

fn libraries() -> &'static Mutex<HashMap<String, CachedLibrary>> {
    static LIBRARIES: OnceLock<Mutex<HashMap<String, CachedLibrary>>> = OnceLock::new();
    LIBRARIES.get_or_init(|| Mutex::new(HashMap::new()))
}

async fn signature(state: &AppState, scope: &FontScope) -> String {
    sqlx::query_as::<_, (String,)>(sql(
        "SELECT ff.id FROM font_files ff INNER JOIN font_families fam ON fam.id = ff.family_id \
         WHERE COALESCE(fam.account_id, '') = $1 ORDER BY ff.id",
    ))
    .bind(scope.key())
    .fetch_all(&state.db)
    .await
    .unwrap_or_default()
    .into_iter()
    .map(|(id,)| id)
    .collect::<Vec<_>>()
    .join(",")
}

type FontRow = (String, String, String, i64, String, Vec<u8>, Option<String>);

async fn load(state: &AppState, scope: &FontScope) -> Vec<CachedFont> {
    let rows = sqlx::query_as::<_, FontRow>(sql(
        "SELECT ff.id, fam.family, ff.file_name, ff.weight, ff.style, ff.data, ff.storage_key \
         FROM font_files ff INNER JOIN font_families fam ON fam.id = ff.family_id \
         WHERE COALESCE(fam.account_id, '') = $1",
    ))
    .bind(scope.key())
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let mut fonts = Vec::with_capacity(rows.len());
    for (file_id, family, file_name, weight, style, data, storage_key) in rows {
        match state.file_storage.load(data, storage_key).await {
            Ok(data) => {
                note_missing(&file_id, true);
                fonts.push(CachedFont { file_id, family, file_name, weight, style, data: Arc::new(data) });
            }
            Err((_, message)) => {
                note_missing(&file_id, false);
                tracing::warn!("Font {file_name} of {family} is missing from storage ({message}). Add the font again to replace it.");
            }
        }
    }
    fonts
}

pub async fn library_fonts(state: &AppState, scope: &FontScope) -> Arc<Vec<CachedFont>> {
    let current = signature(state, scope).await;
    if current.is_empty() {
        return Arc::new(Vec::new());
    }
    if let Ok(cached) = libraries().lock() {
        if let Some(library) = cached.get(scope.key()).filter(|library| library.signature == current) {
            return library.fonts.clone();
        }
    }

    let fonts = Arc::new(load(state, scope).await);
    if let Ok(mut cached) = libraries().lock() {
        if cached.len() >= MAX_CACHED_LIBRARIES {
            cached.clear();
        }
        cached.insert(scope.key().to_string(), CachedLibrary { signature: current, fonts: fonts.clone() });
    }
    fonts
}
