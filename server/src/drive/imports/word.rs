use std::io::{Cursor, Read};

use axum::http::StatusCode;

use crate::drive::projects::zip_import::ArchiveFile;

type ApiError = (StatusCode, String);

const MEDIA_FOLDER: &str = "word/media/";
const MAX_MEDIA_FILES: usize = 500;
const MAX_MEDIA_BYTES: u64 = 50 * 1024 * 1024;

fn media_files(bytes: &[u8]) -> Vec<ArchiveFile> {
    let Ok(mut archive) = zip::ZipArchive::new(Cursor::new(bytes)) else { return Vec::new() };
    let mut media = Vec::new();
    let mut total = 0u64;
    for index in 0..archive.len() {
        let Ok(mut entry) = archive.by_index(index) else { continue };
        let Ok(name) = entry.name().map(|name| name.to_string()) else { continue };
        let Some(file_name) = name.strip_prefix(MEDIA_FOLDER).filter(|rest| !rest.is_empty() && !rest.contains('/')) else { continue };
        total += entry.size();
        if media.len() >= MAX_MEDIA_FILES || total > MAX_MEDIA_BYTES {
            break;
        }
        let mut data = Vec::new();
        if entry.read_to_end(&mut data).is_ok() {
            media.push(ArchiveFile { path: format!("media/{file_name}"), data });
        }
    }
    media
}

pub async fn project_files(bytes: Vec<u8>, language: &str) -> Result<(Vec<ArchiveFile>, String), ApiError> {
    let target = if language == "latex" { "latex" } else { "typst" };
    let mut text = crate::compile::pandoc::convert("docx", target, bytes.clone()).await?;
    let entrypoint = if language == "latex" { "main.tex" } else { "main.typ" };
    if language == "latex" {
        let body = String::from_utf8_lossy(&text).to_string();
        text = format!("\\documentclass{{article}}\n\\usepackage{{graphicx}}\n\\usepackage{{hyperref}}\n\n\\begin{{document}}\n\n{body}\n\\end{{document}}\n").into_bytes();
    }
    let media = tokio::task::spawn_blocking(move || media_files(&bytes)).await.unwrap_or_default();
    let mut files = vec![ArchiveFile { path: entrypoint.to_string(), data: text }];
    files.extend(media);
    Ok((files, entrypoint.to_string()))
}
