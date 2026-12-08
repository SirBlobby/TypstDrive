use axum::{extract::State, http::StatusCode, Json};
use uuid::Uuid;

use crate::{
    accounts::sessions::CurrentSession,
    db::sql,
    drive::projects::decode_text_blob,
    packages::models::{Package, PublishPackageRequest}, drive::models::Project,
    packages::handles,
    packages::manifest::Manifest,
    packages::policy::{is_admin, load_policy, PackagePolicy},
    packages::publishers,
    packages::visibility,
    sharing::access::{project_access, AccessRole},
    AppState,
};

fn is_valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

fn is_valid_version(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

async fn check_new_version(state: &AppState, policy: &PackagePolicy, package_id: &str, version: &str) -> Result<(), (StatusCode, String)> {
    let versions = sqlx::query_as::<_, (String,)>(sql("SELECT version FROM package_versions WHERE package_id = $1"))
        .bind(package_id)
        .fetch_all(&state.db)
        .await
        .map_err(crate::http::server_errors::hidden)?;
    if versions.iter().any(|(published,)| published == version) {
        return Err((StatusCode::CONFLICT, format!("Version {version} already published; versions are immutable")));
    }
    policy.check_version_count(versions.len() as i64)
}

pub async fn publishable_project(state: &AppState, project_id: &str, user_id: &str) -> Result<Project, (StatusCode, String)> {
    let (project, role) = project_access(state, project_id, &Some(user_id.to_string()))
        .await
        .ok_or((StatusCode::NOT_FOUND, "Project not found".to_string()))?;
    if role != AccessRole::Owner {
        return Err((StatusCode::FORBIDDEN, "Only the project owner, or members of its team, can publish it".to_string()));
    }
    if project.owner_id != user_id && !crate::teams::policy::load_policy(state).await.enabled {
        return Err((StatusCode::FORBIDDEN, "Team spaces are turned off on this server".to_string()));
    }
    Ok(project)
}

pub async fn publish_package(
    State(state): State<AppState>,
    session: CurrentSession,
    Json(payload): Json<PublishPackageRequest>,
) -> Result<Json<Package>, (StatusCode, String)> {
    Ok(Json(publish_project(&state, &session.0.user_id, payload).await?))
}

pub async fn publish_project(state: &AppState, user_id: &str, payload: PublishPackageRequest) -> Result<Package, (StatusCode, String)> {
    let user_is_admin = is_admin(state, user_id).await?;
    let policy = load_policy(state).await;
    policy.check_can_publish(user_is_admin)?;

    let project = publishable_project(state, &payload.project_id, user_id).await?;
    let publisher_id = payload.publisher_id.clone().unwrap_or_else(|| project.owner_id.clone());
    if publisher_id != project.owner_id {
        publishers::check_can_publish_as(state, user_id, &publisher_id).await?;
    }

    if crate::compile::latex::is_latex_path(&project.entrypoint) {
        return Err((StatusCode::BAD_REQUEST, "LaTeX projects cannot be published as packages".to_string()));
    }

    let files = sqlx::query_as::<_, (String, String, Option<Vec<u8>>)>(
        sql("SELECT path, kind, content FROM project_files WHERE project_id = $1")
    )
    .bind(&project.id)
    .fetch_all(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    let mut snapshot: Vec<(String, Vec<u8>)> = Vec::new();
    let mut manifest_text: Option<String> = None;
    for (path, kind, content) in files {
        let bytes = if kind == "binary" {
            content.unwrap_or_default()
        } else {
            decode_text_blob(&content.unwrap_or_default()).into_bytes()
        };
        if path == "typst.toml" {
            manifest_text = Some(String::from_utf8_lossy(&bytes).to_string());
        }
        snapshot.push((path, bytes));
    }

    let package_size: i64 = snapshot.iter().map(|(_, bytes)| bytes.len() as i64).sum();
    policy.check_package_size(package_size)?;

    let manifest_text = manifest_text
        .ok_or((StatusCode::BAD_REQUEST, "Project has no typst.toml manifest".to_string()))?;
    let manifest: Manifest = toml::from_str(&manifest_text)
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Invalid typst.toml: {}", e)))?;

    let name = manifest.package.name.trim().to_string();
    let version = payload.version.unwrap_or(manifest.package.version).trim().to_string();
    let entrypoint = manifest.package.entrypoint.unwrap_or_else(|| "lib.typ".to_string());

    if !is_valid_name(&name) {
        return Err((StatusCode::BAD_REQUEST, "Invalid package name (lowercase letters, digits, '-' and '_' only)".to_string()));
    }
    if !is_valid_version(&version) {
        return Err((StatusCode::BAD_REQUEST, "Version must be in the form major.minor.patch".to_string()));
    }

    if let Some(template) = &manifest.template {
        let paths: Vec<&str> = snapshot.iter().map(|(path, _)| path.as_str()).collect();
        template.check_files(&paths).map_err(|message| (StatusCode::BAD_REQUEST, message))?;
    }

    let handle = handles::claim(state, &publisher_id).await?;
    let existing = visibility::find_owned(state, &publisher_id, &name).await?;

    if let Some(package) = &existing {
        check_new_version(state, &policy, &package.id, &version).await?;
    }

    let mut transaction = state.db.begin().await.map_err(crate::http::server_errors::hidden)?;
    let package_id = match existing {
        Some(package) => package.id,
        None => {
            let package_visibility = policy.visibility_for_new_package(payload.visibility.as_deref(), user_is_admin)?;
            let package_id = Uuid::new_v4().to_string();
            sqlx::query(sql("INSERT INTO packages (id, owner_id, namespace, name, description, visibility) VALUES ($1, $2, $3, $4, $5, $6)"))
                .bind(&package_id)
                .bind(&publisher_id)
                .bind(&handle)
                .bind(&name)
                .bind(&manifest.package.description)
                .bind(package_visibility)
                .execute(&mut *transaction)
                .await
                .map_err(crate::http::server_errors::hidden)?;
            package_id
        }
    };

    let version_id = Uuid::new_v4().to_string();
    sqlx::query(sql("INSERT INTO package_versions (id, package_id, version, entrypoint, manifest) VALUES ($1, $2, $3, $4, $5)"))
        .bind(&version_id)
        .bind(&package_id)
        .bind(&version)
        .bind(&entrypoint)
        .bind(manifest_text.into_bytes())
        .execute(&mut *transaction)
        .await
        .map_err(crate::http::server_errors::hidden)?;

    for (path, data) in snapshot {
        sqlx::query(sql("INSERT INTO package_files (id, version_id, path, data) VALUES ($1, $2, $3, $4)"))
            .bind(Uuid::new_v4().to_string())
            .bind(&version_id)
            .bind(&path)
            .bind(&data)
            .execute(&mut *transaction)
            .await
            .map_err(crate::http::server_errors::hidden)?;
    }
    transaction.commit().await.map_err(crate::http::server_errors::hidden)?;

    let mut package = visibility::find_by_id(state, &package_id)
        .await?
        .ok_or((StatusCode::NOT_FOUND, "Package not found".to_string()))?;
    package.latest_version = Some(version);
    Ok(package)
}
