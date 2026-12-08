pub mod available;
pub mod cache;
pub mod drive_fonts;
pub mod google;
pub mod handlers;
pub mod intake;
pub mod latex;
pub mod library;
pub mod permissions;
pub mod policy;

use std::collections::HashMap;

use axum::http::StatusCode;

use crate::AppState;

pub type ApiError = (StatusCode, String);

pub const COMPILE_FOLDER: &str = "typserif-fonts/";
const FONT_EXTENSIONS: [&str; 4] = [".ttf", ".otf", ".ttc", ".otc"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FontScope {
    Server,
    Account(String),
}

impl FontScope {
    pub fn account_id(&self) -> Option<&str> {
        match self {
            Self::Server => None,
            Self::Account(id) => Some(id),
        }
    }

    pub fn key(&self) -> &str {
        self.account_id().unwrap_or("")
    }
}

pub fn internal_error(error: impl std::fmt::Display) -> ApiError {
    crate::http::server_errors::hidden(error)
}

pub fn is_font_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    FONT_EXTENSIONS.iter().any(|extension| lower.ends_with(extension))
}

pub fn extension_of(name: &str) -> &'static str {
    let lower = name.to_lowercase();
    FONT_EXTENSIONS.iter().find(|extension| lower.ends_with(*extension)).copied().unwrap_or(".ttf")
}

pub async fn available_families(state: &AppState, owner_id: &str) -> Vec<String> {
    let mut families = std::collections::BTreeSet::new();
    for scope in [FontScope::Server, FontScope::Account(owner_id.to_string())] {
        families.extend(library::family_names(state, &scope).await);
    }
    families.into_iter().collect()
}

pub async fn add_library_fonts(state: &AppState, owner_id: &str, files: &mut HashMap<String, Vec<u8>>) {
    let mut fonts = Vec::new();
    for scope in [FontScope::Server, FontScope::Account(owner_id.to_string())] {
        fonts.extend(cache::library_fonts(state, &scope).await.iter().cloned());
    }
    for font in &fonts {
        files.insert(font.compile_path(), font.data.to_vec());
    }
    for (path, contents) in latex::fontspec_files(&fonts) {
        files.entry(path).or_insert_with(|| contents.into_bytes());
    }
}
