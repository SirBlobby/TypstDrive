use std::collections::HashMap;

use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use axum_extra::extract::cookie::SignedCookieJar;

use super::create::mime_type;
use super::files::{check_layout, check_limits, TemplateFile};
use super::index::{author_name, version_parts, Template};
use super::{internal_error, self_imports, ApiError};
use crate::db::sql;
use crate::packages::imports::{load_version, visible_version_id, PackageImport};
use crate::packages::manifest::{clean_path, Manifest};
use crate::AppState;

type VersionRow = (String, String, String, String, Option<Vec<u8>>);

fn not_found() -> ApiError {
    (StatusCode::NOT_FOUND, "Template not found".to_string())
}

fn session_user(jar: &SignedCookieJar) -> Result<String, ApiError> {
    jar.get("session_user_id")
        .map(|cookie| cookie.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))
}

fn published_seconds(created_at: &str) -> Option<i64> {
    let published = chrono::NaiveDateTime::parse_from_str(created_at, "%Y-%m-%d %H:%M:%S").ok()?;
    Some(published.and_utc().timestamp())
}

fn template_from(package: &PackageImport, manifest: &[u8], created_at: &str) -> Option<Template> {
    let manifest: Manifest = toml::from_str(std::str::from_utf8(manifest).ok()?).ok()?;
    let template = manifest.template?;
    let details = manifest.package;
    Some(Template {
        namespace: package.namespace.clone(),
        name: package.name.clone(),
        version: package.version.clone(),
        description: details.description.unwrap_or_default(),
        authors: details.authors.iter().map(|author| author_name(author)).filter(|name| !name.is_empty()).collect(),
        categories: details.categories,
        disciplines: details.disciplines,
        keywords: details.keywords,
        has_thumbnail: template.thumbnail.is_some(),
        updated_at: published_seconds(created_at),
        template_path: template.path,
        entrypoint: template.entrypoint,
        thumbnail_path: template.thumbnail,
    })
}

async fn visible_versions(state: &AppState, account_id: &str) -> Result<Vec<VersionRow>, ApiError> {
    sqlx::query_as::<_, VersionRow>(sql(
        "SELECT COALESCE(h.handle, p.namespace), p.name, v.version, v.created_at, v.manifest \
         FROM package_versions v \
         JOIN packages p ON p.id = v.package_id \
         LEFT JOIN package_handles h ON h.account_id = p.owner_id \
         WHERE (p.visibility = 'public' OR p.owner_id = $1 \
         OR EXISTS (SELECT 1 FROM package_members m WHERE m.package_id = p.id AND m.user_id = $2) \
         OR EXISTS (SELECT 1 FROM package_teams t WHERE t.package_id = p.id AND (t.team_id = $3 \
         OR t.team_id IN (SELECT tm.team_id FROM team_members tm WHERE tm.user_id = $4))))",
    ))
    .bind(account_id)
    .bind(account_id)
    .bind(account_id)
    .bind(account_id)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)
}

pub async fn list_templates(State(state): State<AppState>, jar: SignedCookieJar) -> Result<Json<Vec<Template>>, ApiError> {
    let account_id = session_user(&jar)?;
    let mut latest: HashMap<(String, String), VersionRow> = HashMap::new();
    for row in visible_versions(&state, &account_id).await? {
        let package = (row.0.clone(), row.1.clone());
        let is_newer = latest.get(&package).is_none_or(|current| version_parts(&row.2) > version_parts(&current.2));
        if is_newer {
            latest.insert(package, row);
        }
    }

    let mut templates: Vec<Template> = latest
        .into_values()
        .filter_map(|(namespace, name, version, created_at, manifest)| {
            template_from(&PackageImport::new(&namespace, &name, &version), &manifest?, &created_at)
        })
        .collect();
    templates.sort_by(|left, right| (&left.name, &left.namespace).cmp(&(&right.name, &right.namespace)));
    Ok(Json(templates))
}

pub async fn find(state: &AppState, account_id: &str, package: &PackageImport) -> Result<Template, ApiError> {
    let version_id = visible_version_id(state, account_id, package).await.ok_or_else(not_found)?;
    let (manifest, created_at) = sqlx::query_as::<_, (Option<Vec<u8>>, String)>(sql("SELECT manifest, created_at FROM package_versions WHERE id = $1"))
        .bind(&version_id)
        .fetch_one(&state.db)
        .await
        .map_err(internal_error)?;
    template_from(package, &manifest.unwrap_or_default(), &created_at).ok_or_else(not_found)
}

pub async fn template_files(state: &AppState, account_id: &str, package: &PackageImport, template: &Template) -> Result<Vec<TemplateFile>, ApiError> {
    check_layout(template)?;
    let folder = format!("{}/", clean_path(&template.template_path));
    let package_files = load_version(state, account_id, package).await.ok_or_else(not_found)?;
    let mut files: Vec<TemplateFile> = package_files
        .into_iter()
        .filter_map(|(path, data)| path.strip_prefix(&folder).map(|path| TemplateFile { path: path.to_string(), data }))
        .collect();
    files.sort_by(|left, right| left.path.cmp(&right.path));
    check_limits(&files)?;
    self_imports::rewrite(&mut files, package);
    Ok(files)
}

pub async fn thumbnail(
    State(state): State<AppState>,
    Path((namespace, name, version)): Path<(String, String, String)>,
    jar: SignedCookieJar,
) -> Result<Response, ApiError> {
    let account_id = session_user(&jar)?;
    let package = PackageImport::new(&namespace, &name, &version);
    let path = find(&state, &account_id, &package).await?.thumbnail_path.ok_or_else(not_found)?;
    let mime_type = mime_type(&path);
    if !mime_type.starts_with("image/") {
        return Err(not_found());
    }

    let version_id = visible_version_id(&state, &account_id, &package).await.ok_or_else(not_found)?;
    let (data,) = sqlx::query_as::<_, (Vec<u8>,)>(sql("SELECT data FROM package_files WHERE version_id = $1 AND path = $2"))
        .bind(&version_id)
        .bind(clean_path(&path))
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?
        .ok_or_else(not_found)?;
    Ok(([(header::CACHE_CONTROL, "private, max-age=3600")], crate::user_content::response(mime_type, data)).into_response())
}
