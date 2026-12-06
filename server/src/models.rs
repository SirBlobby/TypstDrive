use serde::{Deserialize, Serialize};
use sqlx::FromRow;

// sqlx::Any maps SQLite INTEGER to i64 (BIGINT), not bool.
// These helpers let us store is_admin as i64 in DB-mapped structs
// while still serializing it as a JSON boolean for the frontend.
mod serde_i64_bool {
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(v: &i64, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_bool(*v != 0)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<i64, D::Error> {
        Ok(if bool::deserialize(d)? { 1 } else { 0 })
    }
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: String,
    pub username: String,
    pub email: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    #[serde(with = "serde_i64_bool")]
    pub is_admin: i64,
    #[serde(with = "serde_i64_bool", default)]
    #[sqlx(default)]
    pub email_verified: i64,
    #[serde(skip)]
    #[sqlx(default)]
    pub password_change_required: i64,
    #[serde(default)]
    #[sqlx(default)]
    pub two_factor_method: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct UserProfile {
    #[serde(flatten)]
    pub user: User,
    pub avatar_updated_at: Option<String>,
    pub has_password: bool,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct AdminUserView {
    pub id: String,
    pub username: String,
    pub email: String,
    #[serde(with = "serde_i64_bool")]
    pub is_admin: i64,
    #[serde(with = "serde_i64_bool")]
    pub email_verified: i64,
    pub created_at: String,
    #[serde(default)]
    #[sqlx(default)]
    pub two_factor_method: Option<String>,
    #[serde(with = "serde_i64_bool", default)]
    #[sqlx(default)]
    pub password_change_required: i64,
    #[serde(default)]
    #[sqlx(default)]
    pub avatar_updated_at: Option<String>,
}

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

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Package {
    pub id: String,
    pub owner_id: String,
    pub namespace: String,
    pub name: String,
    pub description: Option<String>,
    pub visibility: String,
    pub created_at: String,
    #[serde(default)]
    #[sqlx(default)]
    pub owner_name: Option<String>,
    #[serde(default)]
    #[sqlx(default)]
    pub latest_version: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct PackageVersion {
    pub id: String,
    pub package_id: String,
    pub version: String,
    pub entrypoint: String,
    pub created_at: String,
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
pub struct PublishPackageRequest {
    pub project_id: String,
    pub version: Option<String>,
    pub visibility: Option<String>,
    pub publisher_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateProfileRequest {
    pub username: String,
    pub email: String,
    pub current_password: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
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

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct CollaboratorView {
    pub id: String,
    pub user_id: String,
    pub username: String,
    pub email: String,
    pub role: String,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InviteRequest {
    pub email: String,
    pub role: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AdminCreateUserRequest {
    pub username: String,
    pub email: String,
    pub is_admin: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct UsagePoint {
    pub date: String,
    pub count: i64,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct ApiKeyView {
    pub id: String,
    pub name: String,
    pub key_prefix: String,
    pub created_at: String,
    pub last_used_at: Option<String>,
    pub rate_limit: i64,
    pub scopes: String,
    pub expires_at: Option<String>,
    #[sqlx(default)]
    pub custom_rate_limit: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateApiKeyRequest {
    pub name: String,
    pub scopes: Option<Vec<String>>,
    pub expires_in_days: Option<i64>,
    pub rate_limit: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SetupRequest {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SetupStatus {
    pub needs_setup: bool,
    pub registration_enabled: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateUserRequest {
    pub is_admin: Option<bool>,
    pub email_verified: Option<bool>,
    pub username: Option<String>,
    pub email: Option<String>,
}
