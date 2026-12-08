use crate::db::sql;
use crate::AppState;

#[derive(Clone)]
pub enum Resource {
    Folder { id: Option<String>, name: String, updated_at: String },
    Document { id: String, name: String, language: Option<String>, updated_at: String },
    File { id: String, name: String, mime_type: String, size: i64, updated_at: String },
    Project { id: String, name: String, updated_at: String },
    ProjectFolder { project_id: String, path: String, name: String },
    ProjectFile { id: String, name: String, mime_type: String, updated_at: String },
}

impl Resource {
    pub fn is_collection(&self) -> bool {
        matches!(self, Self::Folder { .. } | Self::Project { .. } | Self::ProjectFolder { .. })
    }

    pub fn name(&self) -> &str {
        match self {
            Self::Folder { name, .. } | Self::Document { name, .. } | Self::File { name, .. } | Self::Project { name, .. } | Self::ProjectFolder { name, .. } | Self::ProjectFile { name, .. } => name,
        }
    }
}

pub fn document_file_name(title: &str, language: Option<&str>) -> String {
    format!("{}.{}", title.replace('/', "-"), crate::compile::latex::file_extension(language))
}

pub async fn folder_children(state: &AppState, owner_id: &str, folder_id: Option<&str>) -> Vec<Resource> {
    let parent = folder_id.unwrap_or_default();
    let mut items = Vec::new();
    let folders = sqlx::query_as::<_, (String, String, String)>(sql(
        "SELECT id, name, created_at FROM folders WHERE owner_id = $1 AND COALESCE(parent_id, '') = $2 AND deleted_at IS NULL ORDER BY name",
    ))
    .bind(owner_id)
    .bind(parent)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();
    items.extend(folders.into_iter().map(|(id, name, updated_at)| Resource::Folder { id: Some(id), name: name.replace('/', "-"), updated_at }));

    let projects = sqlx::query_as::<_, (String, String, String)>(sql(
        "SELECT id, name, updated_at FROM projects WHERE owner_id = $1 AND COALESCE(folder_id, '') = $2 AND deleted_at IS NULL ORDER BY name",
    ))
    .bind(owner_id)
    .bind(parent)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();
    items.extend(projects.into_iter().map(|(id, name, updated_at)| Resource::Project { id, name: name.replace('/', "-"), updated_at }));

    let documents = sqlx::query_as::<_, (String, String, Option<String>, String)>(sql(
        "SELECT id, title, language, updated_at FROM documents WHERE owner_id = $1 AND COALESCE(folder_id, '') = $2 AND deleted_at IS NULL ORDER BY title",
    ))
    .bind(owner_id)
    .bind(parent)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();
    items.extend(documents.into_iter().map(|(id, title, language, updated_at)| Resource::Document {
        name: document_file_name(&title, language.as_deref()),
        id,
        language,
        updated_at,
    }));

    let files = sqlx::query_as::<_, (String, String, String, i64, String)>(sql(
        "SELECT id, name, mime_type, size_bytes, COALESCE(updated_at, created_at) FROM files WHERE owner_id = $1 AND COALESCE(folder_id, '') = $2 AND deleted_at IS NULL ORDER BY name",
    ))
    .bind(owner_id)
    .bind(parent)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();
    items.extend(files.into_iter().map(|(id, name, mime_type, size, updated_at)| Resource::File { id, name, mime_type, size, updated_at }));
    items
}

pub async fn project_children(state: &AppState, project_id: &str, folder_path: &str) -> Vec<Resource> {
    let rows = sqlx::query_as::<_, (String, String, String, String)>(sql("SELECT id, path, mime_type, updated_at FROM project_files WHERE project_id = $1 ORDER BY path"))
        .bind(project_id)
        .fetch_all(&state.db)
        .await
        .unwrap_or_default();
    let prefix = if folder_path.is_empty() { String::new() } else { format!("{folder_path}/") };
    let mut seen_folders = Vec::new();
    let mut items = Vec::new();
    for (id, path, mime_type, updated_at) in rows {
        let Some(rest) = path.strip_prefix(&prefix) else { continue };
        match rest.split_once('/') {
            Some((folder, _)) => {
                if !seen_folders.contains(&folder.to_string()) {
                    seen_folders.push(folder.to_string());
                    items.push(Resource::ProjectFolder { project_id: project_id.to_string(), path: format!("{prefix}{folder}"), name: folder.to_string() });
                }
            }
            None => items.push(Resource::ProjectFile { id, name: rest.to_string(), mime_type, updated_at }),
        }
    }
    items
}

pub async fn children(state: &AppState, owner_id: &str, resource: &Resource) -> Vec<Resource> {
    match resource {
        Resource::Folder { id, .. } => folder_children(state, owner_id, id.as_deref()).await,
        Resource::Project { id, .. } => project_children(state, id, "").await,
        Resource::ProjectFolder { project_id, path, .. } => project_children(state, project_id, path).await,
        _ => Vec::new(),
    }
}

pub fn root() -> Resource {
    Resource::Folder { id: None, name: String::new(), updated_at: crate::db::timestamp_now() }
}

pub async fn resolve(state: &AppState, owner_id: &str, segments: &[String]) -> Option<Resource> {
    let mut current = root();
    for segment in segments {
        let next = children(state, owner_id, &current).await.into_iter().find(|child| child.name() == segment)?;
        current = next;
    }
    Some(current)
}
