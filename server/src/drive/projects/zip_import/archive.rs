use std::io::{Cursor, Read};

use axum::http::StatusCode;

use super::policy::ZipImportPolicy;
use super::{ArchiveFile, ApiError};

const BYTES_PER_MB: u64 = 1024 * 1024;
const MAC_RESOURCE_FOLDER: &str = "__MACOSX";

fn rejected(message: impl Into<String>) -> ApiError {
    (StatusCode::BAD_REQUEST, message.into())
}

fn too_large(message: impl Into<String>) -> ApiError {
    (StatusCode::PAYLOAD_TOO_LARGE, message.into())
}

fn archive_path(name: &std::path::Path) -> Option<String> {
    let parts: Vec<String> = name
        .components()
        .map(|part| match part {
            std::path::Component::Normal(segment) => segment.to_str().map(str::to_string),
            _ => None,
        })
        .collect::<Option<_>>()?;
    let hidden = parts.iter().any(|part| part.starts_with('.') || part == MAC_RESOURCE_FOLDER);
    (!parts.is_empty() && !hidden).then(|| parts.join("/"))
}

pub fn unpack(bytes: Vec<u8>, policy: &ZipImportPolicy) -> Result<Vec<ArchiveFile>, ApiError> {
    Ok(without_shared_folder(unpack_keeping_folders(bytes, policy)?))
}

/// Unpacks without removing a folder shared by every file, for archives uploaded into a folder of an existing project.
pub fn unpack_keeping_folders(bytes: Vec<u8>, policy: &ZipImportPolicy) -> Result<Vec<ArchiveFile>, ApiError> {
    let max_files = policy.max_files as usize;
    let max_file_bytes = policy.max_file_mb * BYTES_PER_MB;
    let max_total_bytes = policy.max_total_mb * BYTES_PER_MB;
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| rejected("This file is not a valid ZIP archive"))?;
    if archive.len() > max_files * 2 {
        return Err(too_large(format!("The archive has more than {max_files} files")));
    }

    let mut files = Vec::new();
    let mut total_bytes: u64 = 0;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|_| rejected("The archive could not be read. Encrypted archives are not supported."))?;
        if entry.is_dir() || entry.is_symlink() {
            continue;
        }
        let Some(path) = entry.enclosed_name().as_deref().and_then(archive_path) else {
            continue;
        };
        if files.len() >= max_files {
            return Err(too_large(format!("The archive has more than {max_files} files")));
        }
        if entry.size() > max_file_bytes {
            return Err(too_large(format!("{path} is larger than {} MB", policy.max_file_mb)));
        }
        let mut data = Vec::new();
        (&mut entry)
            .take(max_file_bytes + 1)
            .read_to_end(&mut data)
            .map_err(|_| rejected(format!("{path} could not be unpacked")))?;
        if data.len() as u64 > max_file_bytes {
            return Err(too_large(format!("{path} is larger than {} MB", policy.max_file_mb)));
        }
        total_bytes += data.len() as u64;
        if total_bytes > max_total_bytes {
            return Err(too_large(format!("The unpacked files are larger than {} MB", policy.max_total_mb)));
        }
        files.push(ArchiveFile { path, data });
    }
    Ok(files)
}

fn without_shared_folder(files: Vec<ArchiveFile>) -> Vec<ArchiveFile> {
    let Some(folder) = files.first().and_then(|file| file.path.split_once('/')).map(|(folder, _)| format!("{folder}/")) else {
        return files;
    };
    if !files.iter().all(|file| file.path.starts_with(&folder)) {
        return files;
    }
    files
        .into_iter()
        .map(|file| ArchiveFile { path: file.path[folder.len()..].to_string(), data: file.data })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str) -> ArchiveFile {
        ArchiveFile { path: path.to_string(), data: Vec::new() }
    }

    fn zip_of(paths: &[&str]) -> Vec<u8> {
        use std::io::Write;
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for path in paths {
            writer.start_file(*path, zip::write::SimpleFileOptions::default()).unwrap();
            writer.write_all(b"x").unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    fn unpacked_paths(files: Vec<ArchiveFile>) -> Vec<String> {
        files.into_iter().map(|file| file.path).collect()
    }

    #[test]
    fn uploads_into_a_project_keep_the_shared_folder() {
        let archive = zip_of(&["thesis/main.typ", "thesis/img/a.png"]);
        let policy = ZipImportPolicy::default();
        assert_eq!(unpacked_paths(unpack_keeping_folders(archive.clone(), &policy).unwrap()), vec!["thesis/main.typ", "thesis/img/a.png"]);
        assert_eq!(unpacked_paths(unpack(archive, &policy).unwrap()), vec!["main.typ", "img/a.png"]);
    }

    #[test]
    fn hidden_and_mac_files_are_skipped() {
        assert_eq!(archive_path(std::path::Path::new("paper/main.typ")).as_deref(), Some("paper/main.typ"));
        assert_eq!(archive_path(std::path::Path::new("__MACOSX/paper/._main.typ")), None);
        assert_eq!(archive_path(std::path::Path::new("paper/.DS_Store")), None);
        assert_eq!(archive_path(std::path::Path::new(".git/config")), None);
    }

    #[test]
    fn a_folder_shared_by_every_file_is_removed() {
        let paths: Vec<String> = without_shared_folder(vec![file("repo/main.typ"), file("repo/img/a.png")]).into_iter().map(|file| file.path).collect();
        assert_eq!(paths, vec!["main.typ", "img/a.png"]);
        let paths: Vec<String> = without_shared_folder(vec![file("repo/main.typ"), file("other.typ")]).into_iter().map(|file| file.path).collect();
        assert_eq!(paths, vec!["repo/main.typ", "other.typ"]);
    }
}
