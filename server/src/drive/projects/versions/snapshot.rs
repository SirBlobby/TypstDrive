use std::collections::HashSet;

use sqlx::AnyConnection;
use uuid::Uuid;

use crate::db::sql;
use crate::drive::projects::decode_text_blob;
use crate::security::hashing::sha256_hex;
use crate::realtime::live_documents;
use crate::AppState;

pub const BINARY_KIND: &str = "binary";

pub struct SnapshotFile {
    pub path: String,
    pub kind: String,
    pub mime_type: String,
    pub content: Vec<u8>,
    pub content_hash: String,
}

impl SnapshotFile {
    fn new(path: String, kind: String, mime_type: String, content: Vec<u8>) -> Self {
        let content_hash = sha256_hex(&content);
        Self { path, kind, mime_type, content, content_hash }
    }

    pub fn is_binary(&self) -> bool {
        self.kind == BINARY_KIND
    }
}

pub struct Snapshot {
    pub entrypoint: String,
    pub files: Vec<SnapshotFile>,
    pub fingerprint: String,
}

fn fingerprint(entrypoint: &str, files: &[SnapshotFile]) -> String {
    let mut summary = format!("{entrypoint}\n");
    for file in files {
        summary.push_str(&format!("{}\0{}\0{}\n", file.path, file.kind, file.content_hash));
    }
    sha256_hex(summary.as_bytes())
}

fn sorted_by_path(mut files: Vec<SnapshotFile>) -> Vec<SnapshotFile> {
    files.sort_by(|first, second| first.path.cmp(&second.path));
    files
}

pub fn blob_id(project_id: &str, content_hash: &str) -> String {
    format!("{project_id}:{content_hash}")
}

async fn current_text(state: &AppState, project_id: &str, file_id: &str, stored: &[u8]) -> String {
    let room = live_documents::project_file_room(project_id, file_id);
    match live_documents::live_text(state, &room).await {
        Some(text) => text,
        None => decode_text_blob(stored),
    }
}

pub async fn capture(state: &AppState, project_id: &str) -> Result<Snapshot, sqlx::Error> {
    let (entrypoint,) = sqlx::query_as::<_, (String,)>(sql("SELECT entrypoint FROM projects WHERE id = $1"))
        .bind(project_id)
        .fetch_one(&state.db)
        .await?;
    let rows = sqlx::query_as::<_, (String, String, String, String, Option<Vec<u8>>)>(sql(
        "SELECT id, path, kind, mime_type, content FROM project_files WHERE project_id = $1",
    ))
    .bind(project_id)
    .fetch_all(&state.db)
    .await?;

    let settings = super::settings::load(state).await;
    let mut files = Vec::with_capacity(rows.len());
    for (file_id, path, kind, mime_type, stored) in rows {
        let stored = stored.unwrap_or_default();
        if !settings.keeps_file(stored.len()) {
            continue;
        }
        let content = if kind == BINARY_KIND {
            stored
        } else {
            current_text(state, project_id, &file_id, &stored).await.into_bytes()
        };
        files.push(SnapshotFile::new(path, kind, mime_type, content));
    }
    let files = sorted_by_path(files);
    let fingerprint = fingerprint(&entrypoint, &files);
    Ok(Snapshot { entrypoint, files, fingerprint })
}

pub async fn load_version_files(state: &AppState, version_id: &str) -> Result<Vec<SnapshotFile>, sqlx::Error> {
    let rows = sqlx::query_as::<_, (String, String, String, String, Option<Vec<u8>>)>(sql(
        "SELECT f.path, f.kind, f.mime_type, f.blob_id, b.content FROM project_version_files f \
         JOIN project_version_blobs b ON b.id = f.blob_id WHERE f.version_id = $1",
    ))
    .bind(version_id)
    .fetch_all(&state.db)
    .await?;

    let files = rows
        .into_iter()
        .map(|(path, kind, mime_type, blob_id, content)| SnapshotFile {
            path,
            kind,
            mime_type,
            content: content.unwrap_or_default(),
            content_hash: blob_id.rsplit(':').next().unwrap_or_default().to_string(),
        })
        .collect();
    Ok(sorted_by_path(files))
}

pub async fn store_files(connection: &mut AnyConnection, project_id: &str, version_id: &str, files: &[SnapshotFile]) -> Result<(), sqlx::Error> {
    let stored_blob_ids: HashSet<String> = sqlx::query_as::<_, (String,)>(sql("SELECT id FROM project_version_blobs WHERE project_id = $1"))
        .bind(project_id)
        .fetch_all(&mut *connection)
        .await?
        .into_iter()
        .map(|(id,)| id)
        .collect();

    let mut written_blob_ids = HashSet::new();
    for file in files {
        let blob_id = blob_id(project_id, &file.content_hash);
        if !stored_blob_ids.contains(&blob_id) && written_blob_ids.insert(blob_id.clone()) {
            sqlx::query(sql("INSERT INTO project_version_blobs (id, project_id, content) VALUES ($1, $2, $3) ON CONFLICT (id) DO NOTHING"))
                .bind(&blob_id)
                .bind(project_id)
                .bind(&file.content)
                .execute(&mut *connection)
                .await?;
        }
        sqlx::query(sql(
            "INSERT INTO project_version_files (id, version_id, path, kind, mime_type, blob_id) VALUES ($1, $2, $3, $4, $5, $6)",
        ))
        .bind(Uuid::new_v4().to_string())
        .bind(version_id)
        .bind(&file.path)
        .bind(&file.kind)
        .bind(&file.mime_type)
        .bind(&blob_id)
        .execute(&mut *connection)
        .await?;
    }
    Ok(())
}
