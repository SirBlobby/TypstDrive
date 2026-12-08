use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use axum_extra::extract::cookie::SignedCookieJar;
use uuid::Uuid;

use crate::{
    sharing::access::{require_folder_access, require_owned_folder},
    compile::latex,
    drive::projects::{encode_text_blob, paths::clean_project_path, project_role},
    desktop::devices::{notify_devices, DeviceEvent},
    drive::models::{CreateProjectRequest, Project, UpdateProjectRequest},
    AppState,
};
use crate::db::sql;

fn default_manifest(name: &str) -> String {
    format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nentrypoint = \"main.typ\"\nauthors = [\"Anonymous\"]\nlicense = \"MIT\"\ndescription = \"\"\n"
    )
}

fn slugify(name: &str) -> String {
    let slug: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let trimmed = slug.trim_matches('-').replace("--", "-");
    if trimmed.is_empty() {
        "my-project".to_string()
    } else {
        trimmed
    }
}

#[derive(serde::Deserialize)]
pub struct ListProjectsQuery {
    pub folder_id: Option<String>,
}

pub async fn list_projects(
    Query(query): Query<ListProjectsQuery>,
    State(state): State<AppState>,
    jar: SignedCookieJar,
) -> Result<Json<Vec<Project>>, (StatusCode, String)> {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;

    let projects = if let Some(folder_id) = query.folder_id {
        require_folder_access(&state, &folder_id, &user_id).await?;
        sqlx::query_as::<_, Project>(
            sql("SELECT id, owner_id, folder_id, name, entrypoint, thumbnail_svg, public_role, created_at, updated_at, CAST((SELECT COALESCE(SUM(LENGTH(f.content)), 0) FROM project_files f WHERE f.project_id = projects.id) AS BIGINT) AS size_bytes FROM projects WHERE folder_id = $1 AND owner_id = (SELECT f.owner_id FROM folders f WHERE f.id = $2) AND deleted_at IS NULL ORDER BY updated_at DESC")
        )
        .bind(&folder_id)
        .bind(&folder_id)
        .fetch_all(&state.db)
        .await
    } else {
        sqlx::query_as::<_, Project>(
            sql("SELECT id, owner_id, folder_id, name, entrypoint, thumbnail_svg, public_role, created_at, updated_at, CAST((SELECT COALESCE(SUM(LENGTH(f.content)), 0) FROM project_files f WHERE f.project_id = projects.id) AS BIGINT) AS size_bytes FROM projects WHERE owner_id = $1 AND folder_id IS NULL AND deleted_at IS NULL ORDER BY updated_at DESC")
        )
        .bind(&user_id)
        .fetch_all(&state.db)
        .await
    }
    .map_err(crate::http::server_errors::hidden)?;

    Ok(Json(projects))
}

pub async fn list_shared_projects(
    State(state): State<AppState>,
    jar: SignedCookieJar,
) -> Result<Json<Vec<Project>>, (StatusCode, String)> {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;

    let projects = sqlx::query_as::<_, Project>(
        sql("SELECT p.id, p.owner_id, p.folder_id, p.name, p.entrypoint, p.thumbnail_svg, \
         p.public_role, p.created_at, p.updated_at, c.role as effective_role \
         FROM projects p \
         INNER JOIN project_collaborators c ON c.project_id = p.id AND c.user_id = $1 \
         WHERE p.deleted_at IS NULL ORDER BY p.updated_at DESC")
    )
    .bind(&user_id)
    .fetch_all(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    Ok(Json(projects))
}

pub async fn create_project(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    Json(payload): Json<CreateProjectRequest>,
) -> Result<Json<Project>, (StatusCode, String)> {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;
    require_owned_folder(&state, &payload.folder_id, &user_id).await?;

    let project_id = Uuid::new_v4().to_string();
    let language = latex::parse_language(payload.language.as_deref())?;
    let entrypoint = latex::project_entrypoint(language);

    sqlx::query(sql("INSERT INTO projects (id, owner_id, folder_id, name, entrypoint) VALUES ($1, $2, $3, $4, $5)"))
    .bind(&project_id)
    .bind(&user_id)
    .bind(&payload.folder_id)
    .bind(&payload.name)
    .bind(entrypoint)
    .execute(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    let project = sqlx::query_as::<_, Project>(sql("SELECT id, owner_id, folder_id, name, entrypoint, thumbnail_svg, public_role, created_at, updated_at FROM projects WHERE id = $1"))
    .bind(&project_id)
    .fetch_one(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    let seeds = if language == latex::LATEX_LANGUAGE {
        vec![(latex::LATEX_PROJECT_ENTRYPOINT, latex::LATEX_STARTER.to_string())]
    } else {
        vec![
            ("typst.toml", default_manifest(&slugify(&payload.name))),
            (latex::TYPST_PROJECT_ENTRYPOINT, "= New Project\n\nStart writing here.\n".to_string()),
        ]
    };
    for (path, content) in seeds {
        let _ = sqlx::query(
            sql("INSERT INTO project_files (id, project_id, path, kind, content, mime_type) VALUES ($1, $2, $3, 'text', $4, 'text/plain')")
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&project_id)
        .bind(path)
        .bind(encode_text_blob(&content))
        .execute(&state.db)
        .await;
    }

    crate::integrations::webhooks::emit(&state, &project.owner_id, "created", crate::integrations::webhooks::EventDetails {
        item_kind: "project",
        item_id: project.id.clone(),
        actor_id: user_id.clone(),
        text: None,
    });
    Ok(Json(project))
}

pub async fn get_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
    jar: SignedCookieJar,
) -> Result<Json<Project>, (StatusCode, String)> {
    let user_id_opt = jar.get("session_user_id").map(|c| c.value().to_string());

    let (mut project, role) = project_role(&state, &id, &user_id_opt)
        .await
        .ok_or((StatusCode::UNAUTHORIZED, "Unauthorized".to_string()))?;

    project.effective_role = Some(role);
    Ok(Json(project))
}

pub async fn update_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
    jar: SignedCookieJar,
    Json(payload): Json<UpdateProjectRequest>,
) -> Result<Json<Project>, (StatusCode, String)> {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;

    let mut project = sqlx::query_as::<_, Project>(
        sql("SELECT id, owner_id, folder_id, name, entrypoint, thumbnail_svg, public_role, created_at, updated_at FROM projects WHERE id = $1 AND owner_id = $2 AND deleted_at IS NULL")
    )
    .bind(&id)
    .bind(&user_id)
    .fetch_optional(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?
    .ok_or((StatusCode::NOT_FOUND, "Project not found".to_string()))?;

    if let Some(name) = payload.name {
        project.name = name;
    }
    if let Some(entrypoint) = payload.entrypoint {
        project.entrypoint = clean_project_path(&entrypoint)?;
    }
    if let Some(folder_id) = payload.folder_id {
        require_owned_folder(&state, &Some(folder_id.clone()), &user_id).await?;
        project.folder_id = if folder_id.is_empty() { None } else { Some(folder_id) };
    }
    if let Some(public_role) = payload.public_role {
        project.public_role = crate::sharing::links::parse_public_role(&public_role)?;
    }

    sqlx::query(sql("UPDATE projects SET name = $1, entrypoint = $2, folder_id = $3, public_role = $4, updated_at = $5 WHERE id = $6 AND owner_id = $7"))
    .bind(&project.name)
    .bind(&project.entrypoint)
    .bind(&project.folder_id)
    .bind(&project.public_role)
    .bind(crate::db::timestamp_now())
    .bind(&id)
    .bind(&user_id)
    .execute(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    let project = sqlx::query_as::<_, Project>(sql("SELECT id, owner_id, folder_id, name, entrypoint, thumbnail_svg, public_role, created_at, updated_at FROM projects WHERE id = $1 AND owner_id = $2 AND deleted_at IS NULL"))
    .bind(&id)
    .bind(&user_id)
    .fetch_one(&state.db)
    .await
    .map_err(crate::http::server_errors::hidden)?;

    crate::sharing::access::revalidate_resource(&state, crate::sharing::access::Resource::Project(id.clone())).await;
    notify_devices(&state, &user_id, DeviceEvent::structure()).await;

    Ok(Json(project))
}

pub async fn delete_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
    jar: SignedCookieJar,
    session: Option<axum::Extension<crate::accounts::sessions::ActiveSession>>,
) -> Result<StatusCode, (StatusCode, String)> {
    let user_id = jar.get("session_user_id").map(|c| c.value().to_string())
        .ok_or((StatusCode::UNAUTHORIZED, "Not logged in".to_string()))?;
    let deleted_by = session.map(|axum::Extension(active)| active.user_id).unwrap_or_else(|| user_id.clone());
    crate::trash::move_to_trash(&state, crate::trash::TrashKind::Project, &id, &user_id, &deleted_by).await?;
    notify_devices(&state, &user_id, DeviceEvent::structure()).await;

    Ok(StatusCode::NO_CONTENT)
}
