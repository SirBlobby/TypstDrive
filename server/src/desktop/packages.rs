use super::*;
use crate::accounts::signed_in::{ActingAccount, SignedInUser};
use crate::packages::models::{Package, PublishPackageRequest};
use crate::packages::imports::{load_version, PackageImport};
use crate::packages::publish::publish_project;

#[derive(Serialize)]
pub struct PackageFileView {
    pub path: String,
    pub data_base64: String,
}

pub async fn download_version(
    State(state): State<AppState>,
    Path((namespace, name, version)): Path<(String, String, String)>,
    ActingAccount(account_id): ActingAccount,
) -> Result<Json<Vec<PackageFileView>>, DesktopError> {
    let package = PackageImport::new(&namespace, &name, &version);
    let package_files = load_version(&state, &account_id, &package)
        .await
        .ok_or((StatusCode::NOT_FOUND, "Package not found".to_string()))?;
    let mut files: Vec<PackageFileView> = package_files
        .into_iter()
        .map(|(path, data)| PackageFileView { path, data_base64: BASE64.encode(data) })
        .collect();
    files.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(Json(files))
}

pub async fn publish(
    State(state): State<AppState>,
    SignedInUser(user_id): SignedInUser,
    Json(payload): Json<PublishPackageRequest>,
) -> Result<Json<Package>, DesktopError> {
    Ok(Json(publish_project(&state, &user_id, payload).await?))
}
