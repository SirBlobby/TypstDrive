pub mod entrypoints;
pub mod file_data;
pub mod files;
pub mod folders;
pub mod handlers;
pub mod paths;
pub mod reviews;
pub mod versions;
pub mod zip_import;

use axum::http::StatusCode;
use std::collections::{HashMap, HashSet};
use yrs::{Doc, GetString, ReadTxn, StateVector, Text, Transact};
use yrs::updates::decoder::Decode;
use yrs::Update;

use crate::{
    sharing::access::{inherited_role, strongest_role, AccessRole},
    compile::compiler::ProjectInput,
    drive::models::Project,
    AppState,
};
use crate::db::sql;

const TEXT_NAME: &str = "typst";

pub fn encode_text_blob(text: &str) -> Vec<u8> {
    let doc = Doc::new();
    let handle = doc.get_or_insert_text(TEXT_NAME);
    handle.insert(&mut doc.transact_mut(), 0, text);
    let bytes = doc.transact().encode_state_as_update_v1(&StateVector::default());
    bytes
}

pub fn decode_text_blob(blob: &[u8]) -> String {
    let doc = Doc::new();
    if let Ok(update) = Update::decode_v1(blob) {
        doc.transact_mut().apply_update(update);
    }
    let handle = doc.get_or_insert_text(TEXT_NAME);
    let text = handle.get_string(&doc.transact());
    text
}

pub(crate) fn is_text_path(path: &str) -> bool {
    let lower = path.to_lowercase();
    [".typ", ".tex", ".toml", ".bib", ".csl", ".yml", ".yaml", ".json", ".md", ".txt", ".csv"]
        .iter()
        .any(|ext| lower.ends_with(ext))
}

fn can_edit_role(role: &str) -> bool {
    matches!(role, "owner" | "editor")
}

fn read_only() -> (StatusCode, String) {
    (StatusCode::FORBIDDEN, "Read-only access".to_string())
}

pub async fn editable_project(
    state: &AppState,
    project_id: &str,
    user_id_opt: &Option<String>,
) -> Result<Project, (StatusCode, String)> {
    let (project, role) = project_role(state, project_id, user_id_opt)
        .await
        .ok_or((StatusCode::UNAUTHORIZED, "Unauthorized".to_string()))?;
    if !can_edit_role(&role) {
        return Err(read_only());
    }
    Ok(project)
}

fn is_entrypoint_candidate(path: &str) -> bool {
    let lower = path.to_lowercase();
    lower.ends_with(".typ") || (lower.ends_with(".tex") && crate::compile::latex::policy::is_enabled())
}

pub fn project_entrypoint_after_removal(current: &str, remaining_paths: &[String]) -> String {
    let mut candidates: Vec<&String> = remaining_paths.iter().filter(|path| is_entrypoint_candidate(path)).collect();
    candidates.sort_by_key(|path| {
        let is_main = path.eq_ignore_ascii_case("main.typ") || path.eq_ignore_ascii_case("main.tex");
        (!is_main, path.matches('/').count(), path.to_lowercase())
    });
    candidates.first().map(|path| path.to_string()).unwrap_or_else(|| current.to_string())
}

pub async fn project_role(
    state: &AppState,
    project_id: &str,
    user_id_opt: &Option<String>,
) -> Option<(Project, String)> {
    let project = sqlx::query_as::<_, Project>(
        sql("SELECT id, owner_id, folder_id, name, entrypoint, thumbnail_svg, public_role, link_password_hash, link_expires_at, created_at, updated_at FROM projects WHERE id = $1 AND deleted_at IS NULL")
    )
    .bind(project_id)
    .fetch_optional(&state.db)
    .await
    .ok()??;

    let mut role = None;
    if let Some(uid) = user_id_opt {
        if &project.owner_id == uid {
            return Some((project, "owner".to_string()));
        }
        role = sqlx::query_as::<_, (String,)>(
            sql("SELECT role FROM project_collaborators WHERE project_id = $1 AND user_id = $2"),
        )
        .bind(project_id)
        .bind(uid)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten()
        .and_then(|(role,)| AccessRole::from_share_role(&role));
        role = strongest_role(role, inherited_role(state, &project.folder_id, &project.owner_id, user_id_opt).await);
        role = strongest_role(role, crate::teams::content_role(state, &project.owner_id, uid).await);
    }

    let public_role = crate::sharing::links::public_access(
        &project.id,
        project.public_role.as_deref(),
        project.link_password_hash.as_deref(),
        project.link_expires_at.as_deref(),
    );
    strongest_role(role, public_role).map(|role| (project, role.as_str().to_string()))
}

#[derive(Clone, Copy)]
pub enum ProjectReader<'a> {
    Owner,
    Collaborator(Option<&'a str>),
}

impl<'a> ProjectReader<'a> {
    pub fn for_role(role: AccessRole, user_id: &'a Option<String>) -> Self {
        if role == AccessRole::Owner {
            Self::Owner
        } else {
            Self::Collaborator(user_id.as_deref())
        }
    }
}

pub async fn assemble_project(
    state: &AppState,
    project: &Project,
    mut overrides: HashMap<String, String>,
    reader: ProjectReader<'_>,
) -> ProjectInput {
    let stored = crate::drive::projects::file_data::load(state, &project.id).await;
    let mut files: HashMap<String, Vec<u8>> = HashMap::with_capacity(stored.len() + overrides.len());
    let mut text_paths: Vec<String> = Vec::new();
    for file in stored {
        let (data, is_text) = match overrides.remove(&file.path) {
            Some(live) => (live.into_bytes(), true),
            None if file.is_binary => (file.content, false),
            None => (decode_text_blob(&file.content).into_bytes(), true),
        };
        if is_text {
            text_paths.push(file.path.clone());
        }
        files.insert(file.path, data);
    }
    for (path, content) in overrides {
        text_paths.push(path.clone());
        files.insert(path, content.into_bytes());
    }

    let project_paths: HashSet<String> = files.keys().cloned().collect();
    let source_texts: Vec<&str> = match reader {
        ProjectReader::Owner => text_paths
            .iter()
            .filter_map(|path| files.get(path))
            .filter_map(|data| std::str::from_utf8(data).ok())
            .collect(),
        ProjectReader::Collaborator(_) => Vec::new(),
    };
    let uploaded = crate::drive::files::data::account_files(state, &project.owner_id, &source_texts, &project_paths).await;
    files.extend(uploaded.into_iter().filter(|(_, data)| matches!(reader, ProjectReader::Owner) || crate::compile::fonts::is_font_data(data)));
    let all_sources: Vec<&str> = text_paths.iter().filter_map(|path| files.get(path)).filter_map(|data| std::str::from_utf8(data).ok()).collect();
    let drawing_reader = match reader {
        ProjectReader::Owner => None,
        ProjectReader::Collaborator(user_id) => user_id,
    };
    let drawings = crate::drive::drawing_images::compile_images(state, &project.owner_id, &all_sources, drawing_reader).await;
    for (path, data) in drawings {
        if !project_paths.contains(&path) {
            files.insert(path, data);
        }
    }
    let mut library_fonts = HashMap::new();
    crate::fonts::add_library_fonts(state, &project.owner_id, &mut library_fonts).await;
    for (path, data) in library_fonts {
        files.entry(path).or_insert(data);
    }

    let package_account = match reader {
        ProjectReader::Owner => project.owner_id.clone(),
        ProjectReader::Collaborator(user_id) => user_id.unwrap_or_default().to_string(),
    };
    let mut input = ProjectInput { entrypoint: project.entrypoint.clone(), files, packages: HashMap::new() };
    crate::packages::imports::attach_imported(state, &mut input, &package_account).await;
    input
}
