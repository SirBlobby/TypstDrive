use axum::http::StatusCode;

use crate::drive::projects::zip_import::archive;
use crate::drive::projects::zip_import::policy::ZipImportPolicy;
use crate::drive::projects::zip_import::ArchiveFile;

type ApiError = (StatusCode, String);

const IMAGE_CALL: &str = "image(\"";

fn percent_decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let Ok(value) = u8::from_str_radix(&text[index + 1..index + 3], 16) {
                decoded.push(value);
                index += 3;
                continue;
            }
        }
        decoded.push(bytes[index]);
        index += 1;
    }
    String::from_utf8(decoded).unwrap_or_else(|_| text.to_string())
}

fn fix_image_paths(typst: &str) -> String {
    let mut output = String::with_capacity(typst.len());
    let mut rest = typst;
    while let Some(start) = rest.find(IMAGE_CALL) {
        let path_start = start + IMAGE_CALL.len();
        let Some(length) = rest[path_start..].find('"') else { break };
        output.push_str(&rest[..path_start]);
        output.push_str(&percent_decoded(&rest[path_start..path_start + length]));
        rest = &rest[path_start + length..];
    }
    output.push_str(rest);
    output
}

fn unpack_all(bytes: Vec<u8>, policy: &ZipImportPolicy) -> Result<Vec<ArchiveFile>, ApiError> {
    let files = archive::unpack(bytes, policy)?;
    let only_archives = !files.is_empty() && files.iter().all(|file| file.path.to_lowercase().ends_with(".zip"));
    if !only_archives {
        return Ok(files);
    }
    let mut inner = Vec::new();
    for file in files {
        inner.extend(archive::unpack(file.data, policy)?);
    }
    Ok(inner)
}

fn depth(path: &str) -> usize {
    path.matches('/').count()
}

pub async fn project_files(bytes: Vec<u8>, policy: ZipImportPolicy) -> Result<(Vec<ArchiveFile>, String), ApiError> {
    let files = tokio::task::spawn_blocking(move || unpack_all(bytes, &policy))
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "The archive could not be unpacked".to_string()))??;
    let mut converted = Vec::with_capacity(files.len());
    let mut pages = Vec::new();
    for file in files {
        let Some(stem) = file.path.strip_suffix(".md") else {
            converted.push(file);
            continue;
        };
        let typst = crate::compile::pandoc::convert("gfm", "typst", file.data).await?;
        let path = format!("{stem}.typ");
        pages.push(path.clone());
        converted.push(ArchiveFile { path, data: fix_image_paths(&String::from_utf8_lossy(&typst)).into_bytes() });
    }
    if pages.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "This ZIP has no Markdown pages. Export from Notion as Markdown and CSV.".to_string()));
    }
    pages.sort_by_key(|path| (depth(path), path.to_lowercase()));
    Ok((converted, pages[0].clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_image_paths_only() {
        let typst = "See 50%25 #image(\"My%20Page/photo%20one.png\") here";
        assert_eq!(fix_image_paths(typst), "See 50%25 #image(\"My Page/photo one.png\") here");
    }
}
