use serde::{Deserialize, Serialize};
use sqlx::FromRow;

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
pub struct PublishPackageRequest {
    pub project_id: String,
    pub version: Option<String>,
    pub visibility: Option<String>,
    pub publisher_id: Option<String>,
}
