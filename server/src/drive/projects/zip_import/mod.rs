pub mod archive;
pub mod handlers;
pub mod policy;

use axum::http::StatusCode;

use crate::drive::projects::{encode_text_blob, is_text_path, paths::clean_project_path, project_entrypoint_after_removal};
use crate::templates::create::mime_type;

pub type ApiError = (StatusCode, String);

const DEFAULT_NAME: &str = "Imported project";
const MAX_NAME_LENGTH: usize = 200;
const MANIFEST: &str = "typst.toml";
const DEFAULT_ENTRYPOINT: &str = "main.typ";

pub struct ArchiveFile {
    pub path: String,
    pub data: Vec<u8>,
}

pub struct StoredFile {
    pub path: String,
    pub kind: &'static str,
    pub content: Vec<u8>,
    pub mime_type: &'static str,
}

pub fn project_name(file_name: Option<&str>) -> String {
    let name = file_name.unwrap_or_default().trim();
    let name = name.strip_suffix(".zip").or_else(|| name.strip_suffix(".ZIP")).unwrap_or(name).trim();
    if name.is_empty() {
        return DEFAULT_NAME.to_string();
    }
    name.chars().take(MAX_NAME_LENGTH).collect()
}

pub fn stored_files(files: Vec<ArchiveFile>) -> Vec<StoredFile> {
    let mut stored: Vec<StoredFile> = Vec::with_capacity(files.len());
    for file in files {
        let Ok(path) = clean_project_path(&file.path) else {
            continue;
        };
        if stored.iter().any(|existing| existing.path.eq_ignore_ascii_case(&path)) {
            continue;
        }
        let (kind, content) = if is_text_path(&path) {
            match String::from_utf8(file.data) {
                Ok(text) => ("text", encode_text_blob(&text)),
                Err(error) => ("binary", error.into_bytes()),
            }
        } else {
            ("binary", file.data)
        };
        stored.push(StoredFile { mime_type: mime_type(&path), path, kind, content });
    }
    stored
}

pub fn declared_entrypoint(files: &[ArchiveFile]) -> Option<String> {
    let manifest = files.iter().find(|file| file.path == MANIFEST)?;
    let table: toml::Table = std::str::from_utf8(&manifest.data).ok()?.parse().ok()?;
    let entrypoint = table.get("package")?.get("entrypoint")?.as_str()?;
    Some(entrypoint.trim_start_matches("./").to_string())
}

pub fn entrypoint(declared: Option<String>, stored: &[StoredFile]) -> String {
    let paths: Vec<String> = stored.iter().map(|file| file.path.clone()).collect();
    if let Some(declared) = declared.filter(|declared| paths.contains(declared)) {
        return declared;
    }
    project_entrypoint_after_removal(DEFAULT_ENTRYPOINT, &paths)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str, data: &str) -> ArchiveFile {
        ArchiveFile { path: path.to_string(), data: data.as_bytes().to_vec() }
    }

    #[test]
    fn names_come_from_the_archive() {
        assert_eq!(project_name(Some("thesis.zip")), "thesis");
        assert_eq!(project_name(Some(".zip")), DEFAULT_NAME);
        assert_eq!(project_name(None), DEFAULT_NAME);
    }

    #[test]
    fn the_manifest_entrypoint_wins() {
        let files = vec![file("typst.toml", "[package]\nentrypoint = \"src/lib.typ\"\n"), file("src/lib.typ", "= Hi"), file("main.typ", "")];
        let declared = declared_entrypoint(&files);
        let stored = stored_files(files);
        assert_eq!(entrypoint(declared, &stored), "src/lib.typ");
    }

    #[test]
    fn text_that_is_not_utf8_is_kept_as_binary() {
        let stored = stored_files(vec![ArchiveFile { path: "notes.txt".to_string(), data: vec![0xff, 0xfe] }]);
        assert_eq!(stored[0].kind, "binary");
    }
}
