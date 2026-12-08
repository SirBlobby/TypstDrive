use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Folder {
    pub id: String,
    pub owner_id: String,
    pub parent_id: Option<String>,
    pub name: String,
    pub created_at: String,
    #[serde(default)]
    #[sqlx(default)]
    pub color: Option<String>,
    #[serde(default)]
    #[sqlx(default)]
    pub effective_role: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct File {
    pub id: String,
    pub owner_id: String,
    pub document_id: Option<String>,
    pub folder_id: Option<String>,
    pub name: String,
    pub mime_type: String,
    pub created_at: String,
    #[serde(default)]
    #[sqlx(default)]
    pub size_bytes: Option<i64>,
    #[serde(default)]
    #[sqlx(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Document {
    pub id: String,
    pub owner_id: String,
    pub folder_id: Option<String>,
    pub title: String,
    pub thumbnail_svg: Option<String>,
    pub public_role: Option<String>,
    #[serde(skip)]
    #[sqlx(default)]
    pub link_password_hash: Option<String>,
    #[serde(default)]
    #[sqlx(default)]
    pub link_expires_at: Option<String>,
    #[serde(default)]
    #[sqlx(default)]
    pub effective_role: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    #[sqlx(default)]
    pub size_bytes: Option<i64>,
    #[serde(default)]
    #[sqlx(default)]
    pub language: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Project {
    pub id: String,
    pub owner_id: String,
    pub folder_id: Option<String>,
    pub name: String,
    pub entrypoint: String,
    pub thumbnail_svg: Option<String>,
    pub public_role: Option<String>,
    #[serde(skip)]
    #[sqlx(default)]
    pub link_password_hash: Option<String>,
    #[serde(default)]
    #[sqlx(default)]
    pub link_expires_at: Option<String>,
    #[serde(default)]
    #[sqlx(default)]
    pub effective_role: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    #[sqlx(default)]
    pub size_bytes: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct ProjectFile {
    pub id: String,
    pub project_id: String,
    pub path: String,
    pub kind: String,
    pub mime_type: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateProjectRequest {
    pub name: String,
    pub folder_id: Option<String>,
    pub template: Option<String>,
    #[serde(default)]
    pub language: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateProjectRequest {
    pub name: Option<String>,
    pub folder_id: Option<String>,
    pub entrypoint: Option<String>,
    pub public_role: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateProjectFileRequest {
    pub path: String,
    pub kind: Option<String>,
    pub content: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateProjectFileRequest {
    pub path: String,
}

#[derive(Debug, Deserialize)]
pub struct RenameProjectFolderRequest {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Deserialize)]
pub struct ProjectFolderQuery {
    pub path: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProjectEntrypoint {
    pub entrypoint: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateFolderRequest {
    pub name: String,
    pub parent_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateDocumentRequest {
    pub title: String,
    pub folder_id: Option<String>,
    pub content: Option<String>,
    #[serde(default)]
    pub language: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateDocumentRequest {
    pub title: Option<String>,
    pub folder_id: Option<String>,
    pub public_role: Option<String>,
}
