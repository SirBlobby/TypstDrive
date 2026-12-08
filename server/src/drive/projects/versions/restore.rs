use std::collections::{HashMap, HashSet};

use axum::http::StatusCode;
use uuid::Uuid;

use crate::db::sql;
use crate::desktop::devices::{notify_devices, DeviceEvent};
use crate::drive::projects::{encode_text_blob, project_entrypoint_after_removal};
use crate::drive::documents::versions::{KIND_AUTO, KIND_RESTORE};
use crate::drive::models::Project;
use crate::realtime::live_documents;
use crate::AppState;

use super::history::{self, NewProjectVersion};
use super::snapshot::{self, SnapshotFile, BINARY_KIND};

type ApiError = (StatusCode, String);

struct ExistingFile {
    id: String,
    kind: String,
    content: Option<Vec<u8>>,
}

struct FileWrite<'a> {
    file: &'a SnapshotFile,
    existing_id: Option<String>,
    content: Vec<u8>,
}

fn internal_error(error: sqlx::Error) -> ApiError {
    crate::http::server_errors::hidden(error)
}

async fn existing_files(state: &AppState, project_id: &str) -> Result<HashMap<String, ExistingFile>, sqlx::Error> {
    let rows = sqlx::query_as::<_, (String, String, String, Option<Vec<u8>>)>(sql(
        "SELECT id, path, kind, content FROM project_files WHERE project_id = $1",
    ))
    .bind(project_id)
    .fetch_all(&state.db)
    .await?;
    Ok(rows.into_iter().map(|(id, path, kind, content)| (path, ExistingFile { id, kind, content })).collect())
}

async fn restored_content(state: &AppState, project_id: &str, file: &SnapshotFile, existing: Option<&ExistingFile>) -> Vec<u8> {
    if file.is_binary() {
        return file.content.clone();
    }
    let text = String::from_utf8_lossy(&file.content);
    match existing.filter(|existing| existing.kind != BINARY_KIND) {
        Some(existing) => {
            let room = live_documents::project_file_room(project_id, &existing.id);
            live_documents::store_text(state, &room, existing.content.as_deref(), &text).await
        }
        None => encode_text_blob(&text),
    }
}

fn restored_entrypoint(saved_entrypoint: &str, files: &[SnapshotFile]) -> String {
    if files.iter().any(|file| file.path == saved_entrypoint) {
        return saved_entrypoint.to_string();
    }
    let paths: Vec<String> = files.iter().map(|file| file.path.clone()).collect();
    project_entrypoint_after_removal(saved_entrypoint, &paths)
}

async fn write_files(state: &AppState, project_id: &str, writes: Vec<FileWrite<'_>>, removed_ids: Vec<String>, entrypoint: &str) -> Result<(), sqlx::Error> {
    let now = crate::db::timestamp_now();
    let mut transaction = state.db.begin().await?;
    for write in writes {
        match write.existing_id {
            Some(file_id) => {
                sqlx::query(sql("UPDATE project_files SET kind = $1, mime_type = $2, content = $3, updated_at = $4 WHERE id = $5"))
                    .bind(&write.file.kind)
                    .bind(&write.file.mime_type)
                    .bind(&write.content)
                    .bind(&now)
                    .bind(&file_id)
                    .execute(&mut *transaction)
                    .await?;
            }
            None => {
                sqlx::query(sql(
                    "INSERT INTO project_files (id, project_id, path, kind, content, mime_type, updated_at) VALUES ($1, $2, $3, $4, $5, $6, $7)",
                ))
                .bind(Uuid::new_v4().to_string())
                .bind(project_id)
                .bind(&write.file.path)
                .bind(&write.file.kind)
                .bind(&write.content)
                .bind(&write.file.mime_type)
                .bind(&now)
                .execute(&mut *transaction)
                .await?;
            }
        }
    }
    for file_id in removed_ids {
        sqlx::query(sql("DELETE FROM project_files WHERE id = $1 AND project_id = $2"))
            .bind(&file_id)
            .bind(project_id)
            .execute(&mut *transaction)
            .await?;
    }
    sqlx::query(sql("UPDATE projects SET entrypoint = $1 WHERE id = $2"))
        .bind(entrypoint)
        .bind(project_id)
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await
}

async fn save_snapshot(state: &AppState, project_id: &str, user_id: &str, kind: &str, label: &str) -> Result<(), ApiError> {
    let current = snapshot::capture(state, project_id).await.map_err(internal_error)?;
    let version = NewProjectVersion { project_id, author_id: user_id, kind, label: Some(label) };
    history::save_version(state, version, &current).await.map_err(internal_error)?;
    Ok(())
}

pub async fn restore(state: &AppState, project: &Project, version_id: &str, user_id: &str) -> Result<(), ApiError> {
    let version = history::find_row(state, &project.id, version_id)
        .await
        .map_err(internal_error)?
        .ok_or((StatusCode::NOT_FOUND, "Version not found".to_string()))?;
    let target_files = snapshot::load_version_files(state, &version.id).await.map_err(internal_error)?;

    save_snapshot(state, &project.id, user_id, KIND_AUTO, "Before restoring an older version").await?;

    let existing = existing_files(state, &project.id).await.map_err(internal_error)?;
    let current_size: i64 = existing.values().map(|file| file.content.as_ref().map_or(0, Vec::len) as i64).sum();
    let restored_size: i64 = target_files.iter().map(|file| file.content.len() as i64).sum();
    crate::accounts::storage::ensure_room(state, &project.owner_id, restored_size - current_size).await?;

    let mut writes = Vec::with_capacity(target_files.len());
    for file in &target_files {
        let existing_file = existing.get(&file.path);
        let content = restored_content(state, &project.id, file, existing_file).await;
        writes.push(FileWrite { file, existing_id: existing_file.map(|existing| existing.id.clone()), content });
    }
    let settings = super::settings::load(state).await;
    let kept_paths: HashSet<&str> = target_files.iter().map(|file| file.path.as_str()).collect();
    let removed_ids: Vec<String> = existing
        .iter()
        .filter(|(path, file)| !kept_paths.contains(path.as_str()) && settings.keeps_file(file.content.as_ref().map_or(0, Vec::len)))
        .map(|(_, file)| file.id.clone())
        .collect();
    let entrypoint = restored_entrypoint(&version.entrypoint, &target_files);
    write_files(state, &project.id, writes, removed_ids, &entrypoint).await.map_err(internal_error)?;

    let restored_label = format!("Restored from {}", version.created_at.get(..16).unwrap_or(&version.created_at));
    save_snapshot(state, &project.id, user_id, KIND_RESTORE, &restored_label).await?;

    notify_devices(state, &project.owner_id, DeviceEvent::project(&project.id)).await;
    crate::drive::activity::mark_project_edited(state, &project.id, Some(user_id)).await;
    Ok(())
}
