use axum::http::StatusCode;
use uuid::Uuid;

use super::resolve::Resource;
use crate::db::sql;
use crate::drive::projects::{decode_text_blob, encode_text_blob};
use crate::file_storage::cleanup::{remove_unused, stored_keys, FileHolder};
use crate::realtime::live_documents::{document_room, live_text, store_text};
use crate::trash::TrashKind;
use crate::AppState;

type ApiError = (StatusCode, String);

const DOCUMENT_EXTENSIONS: [(&str, &str); 2] = [(".typ", "typst"), (".tex", "latex")];

fn internal_error(error: impl ToString) -> ApiError {
    crate::http::server_errors::hidden(error)
}

fn read_only() -> ApiError {
    (StatusCode::FORBIDDEN, "This item is read-only over WebDAV".to_string())
}

async fn stored_document(state: &AppState, id: &str) -> Result<Option<Vec<u8>>, ApiError> {
    sqlx::query_as::<_, (Option<Vec<u8>>,)>(sql("SELECT content FROM documents WHERE id = $1"))
        .bind(id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)
        .map(|row| row.and_then(|(content,)| content))
}

pub async fn read(state: &AppState, resource: &Resource) -> Result<Vec<u8>, ApiError> {
    match resource {
        Resource::Document { id, language, .. } => {
            let stored = stored_document(state, id).await?;
            if language.as_deref() == Some(crate::compile::latex::DRAWING_LANGUAGE) {
                return Ok(crate::drive::drawings::excalidraw_file(stored.as_deref()).into_bytes());
            }
            let text = match live_text(state, &document_room(id)).await {
                Some(text) => text,
                None => decode_text_blob(stored.as_deref().unwrap_or_default()),
            };
            Ok(text.into_bytes())
        }
        Resource::File { id, .. } => {
            let (data, storage_key) = sqlx::query_as::<_, (Vec<u8>, Option<String>)>(sql("SELECT data, storage_key FROM files WHERE id = $1"))
                .bind(id)
                .fetch_one(&state.db)
                .await
                .map_err(internal_error)?;
            state.file_storage.load(data, storage_key).await
        }
        Resource::ProjectFile { id, .. } => {
            let (kind, content) = sqlx::query_as::<_, (String, Option<Vec<u8>>)>(sql("SELECT kind, content FROM project_files WHERE id = $1"))
                .bind(id)
                .fetch_one(&state.db)
                .await
                .map_err(internal_error)?;
            let content = content.unwrap_or_default();
            Ok(if kind == "text" { decode_text_blob(&content).into_bytes() } else { content })
        }
        _ => Err((StatusCode::METHOD_NOT_ALLOWED, "Folders cannot be downloaded this way".to_string())),
    }
}

pub async fn write_existing(state: &AppState, user_id: &str, resource: &Resource, data: Vec<u8>) -> Result<(), ApiError> {
    match resource {
        Resource::Document { id, language, .. } if language.as_deref() != Some(crate::compile::latex::DRAWING_LANGUAGE) => {
            let text = String::from_utf8(data).map_err(|_| (StatusCode::BAD_REQUEST, "Documents must be UTF-8 text".to_string()))?;
            let stored = stored_document(state, id).await?;
            let merged = store_text(state, &document_room(id), stored.as_deref(), &text).await;
            sqlx::query(sql("UPDATE documents SET content = $1, updated_at = $2, last_edited_by = $3 WHERE id = $4"))
                .bind(&merged)
                .bind(crate::db::timestamp_now())
                .bind(user_id)
                .bind(id)
                .execute(&state.db)
                .await
                .map_err(internal_error)?;
            Ok(())
        }
        Resource::File { id, name, size, .. } => {
            crate::integrations::virus_scan::check(&data, name).await?;
            crate::accounts::storage::ensure_room(state, user_id, data.len() as i64 - size).await?;
            let stored = state.file_storage.store(data).await?;
            let previous_keys = stored_keys(state, FileHolder::File(id)).await;
            sqlx::query(sql("UPDATE files SET data = $1, storage_key = $2, size_bytes = $3, updated_at = $4, last_edited_by = $5 WHERE id = $6"))
                .bind(&stored.inline_data)
                .bind(&stored.storage_key)
                .bind(stored.size_bytes)
                .bind(crate::db::timestamp_now())
                .bind(user_id)
                .bind(id)
                .execute(&state.db)
                .await
                .map_err(internal_error)?;
            remove_unused(state, previous_keys);
            Ok(())
        }
        _ => Err(read_only()),
    }
}

pub async fn create(state: &AppState, user_id: &str, folder_id: Option<&str>, name: &str, data: Vec<u8>) -> Result<(), ApiError> {
    if name.starts_with("._") || name == ".DS_Store" || name.eq_ignore_ascii_case("desktop.ini") || name.eq_ignore_ascii_case("thumbs.db") {
        return Ok(());
    }
    crate::accounts::storage::ensure_room(state, user_id, data.len() as i64).await?;
    if let Some((title, language)) = DOCUMENT_EXTENSIONS.iter().find_map(|(extension, language)| name.strip_suffix(extension).map(|title| (title, *language))) {
        let text = String::from_utf8(data).map_err(|_| (StatusCode::BAD_REQUEST, "Documents must be UTF-8 text".to_string()))?;
        sqlx::query(sql("INSERT INTO documents (id, owner_id, folder_id, title, content, language) VALUES ($1, $2, $3, $4, $5, $6)"))
            .bind(Uuid::new_v4().to_string())
            .bind(user_id)
            .bind(folder_id)
            .bind(title)
            .bind(encode_text_blob(&text))
            .bind(language)
            .execute(&state.db)
            .await
            .map_err(internal_error)?;
        return Ok(());
    }
    crate::integrations::virus_scan::check(&data, name).await?;
    let stored = state.file_storage.store(data).await?;
    sqlx::query(sql("INSERT INTO files (id, owner_id, folder_id, name, mime_type, data, size_bytes, storage_key) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)"))
        .bind(Uuid::new_v4().to_string())
        .bind(user_id)
        .bind(folder_id)
        .bind(name)
        .bind(crate::templates::create::mime_type(name))
        .bind(&stored.inline_data)
        .bind(stored.size_bytes)
        .bind(&stored.storage_key)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(())
}

pub async fn create_folder(state: &AppState, user_id: &str, parent_id: Option<&str>, name: &str) -> Result<(), ApiError> {
    sqlx::query(sql("INSERT INTO folders (id, owner_id, parent_id, name) VALUES ($1, $2, $3, $4)"))
        .bind(Uuid::new_v4().to_string())
        .bind(user_id)
        .bind(parent_id)
        .bind(name)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(())
}

pub async fn delete(state: &AppState, user_id: &str, resource: &Resource) -> Result<(), ApiError> {
    let (kind, id) = match resource {
        Resource::Document { id, .. } => (TrashKind::Document, id),
        Resource::File { id, .. } => (TrashKind::File, id),
        Resource::Project { id, .. } => (TrashKind::Project, id),
        Resource::Folder { id: Some(id), .. } => (TrashKind::Folder, id),
        _ => return Err(read_only()),
    };
    crate::trash::marking::move_to_trash(state, kind, id, user_id, user_id).await
}

async fn folder_is_inside(state: &AppState, folder_id: &str, possible_parent: Option<&str>) -> bool {
    let mut current = possible_parent.map(str::to_string);
    while let Some(id) = current {
        if id == folder_id {
            return true;
        }
        current = sqlx::query_as::<_, (Option<String>,)>(sql("SELECT parent_id FROM folders WHERE id = $1"))
            .bind(&id)
            .fetch_optional(&state.db)
            .await
            .ok()
            .flatten()
            .and_then(|(parent,)| parent);
    }
    false
}

pub async fn move_to(state: &AppState, resource: &Resource, folder_id: Option<&str>, new_name: &str) -> Result<(), ApiError> {
    let now = crate::db::timestamp_now();
    match resource {
        Resource::Document { id, language, .. } => {
            let extension = format!(".{}", crate::compile::latex::file_extension(language.as_deref()));
            let title = new_name.strip_suffix(&extension).ok_or((StatusCode::BAD_REQUEST, format!("Keep the {extension} ending")))?;
            sqlx::query(sql("UPDATE documents SET title = $1, folder_id = $2, updated_at = $3 WHERE id = $4"))
                .bind(title)
                .bind(folder_id)
                .bind(&now)
                .bind(id)
                .execute(&state.db)
                .await
                .map_err(internal_error)?;
        }
        Resource::File { id, .. } => {
            sqlx::query(sql("UPDATE files SET name = $1, folder_id = $2, updated_at = $3 WHERE id = $4"))
                .bind(new_name)
                .bind(folder_id)
                .bind(&now)
                .bind(id)
                .execute(&state.db)
                .await
                .map_err(internal_error)?;
        }
        Resource::Project { id, .. } => {
            sqlx::query(sql("UPDATE projects SET name = $1, folder_id = $2, updated_at = $3 WHERE id = $4"))
                .bind(new_name)
                .bind(folder_id)
                .bind(&now)
                .bind(id)
                .execute(&state.db)
                .await
                .map_err(internal_error)?;
        }
        Resource::Folder { id: Some(id), .. } => {
            if folder_is_inside(state, id, folder_id).await {
                return Err((StatusCode::CONFLICT, "A folder cannot go inside itself".to_string()));
            }
            sqlx::query(sql("UPDATE folders SET name = $1, parent_id = $2 WHERE id = $3"))
                .bind(new_name)
                .bind(folder_id)
                .bind(id)
                .execute(&state.db)
                .await
                .map_err(internal_error)?;
        }
        _ => return Err(read_only()),
    }
    Ok(())
}
