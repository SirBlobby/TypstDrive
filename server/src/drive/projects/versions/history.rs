use std::collections::BTreeSet;

use serde::Serialize;
use uuid::Uuid;

use crate::db::{sql, sql_owned};
use crate::drive::people::{load_people, PersonSummary};
use crate::drive::documents::versions::{is_plain_auto_save, split_ids, started_recently, KIND_AUTO};
use crate::AppState;

use super::snapshot::{self, Snapshot};

#[derive(sqlx::FromRow)]
pub struct VersionRow {
    pub id: String,
    pub project_id: String,
    pub user_id: String,
    pub created_at: String,
    pub updated_at: Option<String>,
    pub kind: String,
    pub label: Option<String>,
    pub editor_ids: Option<String>,
    pub entrypoint: String,
    pub fingerprint: String,
}

#[derive(Serialize)]
pub struct ProjectVersionView {
    pub id: String,
    pub project_id: String,
    pub author: Option<PersonSummary>,
    pub editors: Vec<PersonSummary>,
    pub created_at: String,
    pub updated_at: Option<String>,
    pub kind: String,
    pub label: Option<String>,
    pub entrypoint: String,
}

pub struct NewProjectVersion<'a> {
    pub project_id: &'a str,
    pub author_id: &'a str,
    pub kind: &'a str,
    pub label: Option<&'a str>,
}

const VERSION_COLUMNS: &str =
    "SELECT id, project_id, user_id, created_at, updated_at, kind, label, editor_ids, entrypoint, fingerprint FROM project_versions";

fn timestamp() -> String {
    chrono::Utc::now().format("%Y-%m-%d %H:%M:%S%.3f").to_string()
}

async fn to_views(state: &AppState, rows: Vec<VersionRow>) -> Vec<ProjectVersionView> {
    let mut all_ids: Vec<String> = Vec::new();
    for row in &rows {
        all_ids.push(row.user_id.clone());
        all_ids.extend(split_ids(&row.editor_ids));
    }
    let directory = load_people(state, &all_ids).await;

    rows.into_iter()
        .map(|row| {
            let mut editor_list = split_ids(&row.editor_ids);
            if editor_list.is_empty() {
                editor_list.push(row.user_id.clone());
            }
            ProjectVersionView {
                author: directory.get(&row.user_id).cloned(),
                editors: editor_list.iter().filter_map(|editor_id| directory.get(editor_id).cloned()).collect(),
                id: row.id,
                project_id: row.project_id,
                created_at: row.created_at,
                updated_at: row.updated_at,
                kind: row.kind,
                label: row.label,
                entrypoint: row.entrypoint,
            }
        })
        .collect()
}

pub async fn list_versions(state: &AppState, project_id: &str) -> Result<Vec<ProjectVersionView>, sqlx::Error> {
    let rows = sqlx::query_as::<_, VersionRow>(sql_owned(format!("{VERSION_COLUMNS} WHERE project_id = $1 ORDER BY created_at DESC, id DESC")))
        .bind(project_id)
        .fetch_all(&state.db)
        .await?;
    Ok(to_views(state, rows).await)
}

pub async fn find_row(state: &AppState, project_id: &str, version_id: &str) -> Result<Option<VersionRow>, sqlx::Error> {
    sqlx::query_as::<_, VersionRow>(sql_owned(format!("{VERSION_COLUMNS} WHERE id = $1 AND project_id = $2")))
        .bind(version_id)
        .bind(project_id)
        .fetch_optional(&state.db)
        .await
}

pub async fn find_version(state: &AppState, project_id: &str, version_id: &str) -> Result<Option<ProjectVersionView>, sqlx::Error> {
    Ok(match find_row(state, project_id, version_id).await? {
        Some(row) => to_views(state, vec![row]).await.pop(),
        None => None,
    })
}

async fn latest_row(state: &AppState, project_id: &str) -> Result<Option<VersionRow>, sqlx::Error> {
    sqlx::query_as::<_, VersionRow>(sql_owned(format!("{VERSION_COLUMNS} WHERE project_id = $1 ORDER BY created_at DESC, id DESC LIMIT 1")))
        .bind(project_id)
        .fetch_optional(&state.db)
        .await
}

fn can_merge(latest: &VersionRow, version: &NewProjectVersion<'_>) -> bool {
    is_plain_auto_save(version.kind, version.label)
        && is_plain_auto_save(&latest.kind, latest.label.as_deref())
        && started_recently(&latest.created_at)
}

fn joined_ids(editors: BTreeSet<String>) -> String {
    editors.into_iter().collect::<Vec<_>>().join(",")
}

pub async fn save_version(state: &AppState, version: NewProjectVersion<'_>, snapshot: &Snapshot) -> Result<Option<String>, sqlx::Error> {
    let latest = latest_row(state, version.project_id).await?;
    if latest.as_ref().is_some_and(|latest| latest.fingerprint == snapshot.fingerprint) {
        return Ok(None);
    }

    let mut editors = crate::drive::activity::take_editors_in_rooms_starting_with(&format!("project:{}:", version.project_id));
    editors.insert(version.author_id.to_string());

    let mut transaction = state.db.begin().await?;
    let version_id = match latest.filter(|latest| can_merge(latest, &version)) {
        Some(latest) => {
            editors.extend(split_ids(&latest.editor_ids));
            sqlx::query(sql("DELETE FROM project_version_files WHERE version_id = $1"))
                .bind(&latest.id)
                .execute(&mut *transaction)
                .await?;
            sqlx::query(sql(
                "UPDATE project_versions SET user_id = $1, editor_ids = $2, updated_at = $3, entrypoint = $4, fingerprint = $5 WHERE id = $6",
            ))
            .bind(version.author_id)
            .bind(joined_ids(editors))
            .bind(timestamp())
            .bind(&snapshot.entrypoint)
            .bind(&snapshot.fingerprint)
            .bind(&latest.id)
            .execute(&mut *transaction)
            .await?;
            latest.id
        }
        None => {
            let version_id = Uuid::new_v4().to_string();
            sqlx::query(sql(
                "INSERT INTO project_versions (id, project_id, user_id, created_at, kind, label, editor_ids, entrypoint, fingerprint) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
            ))
            .bind(&version_id)
            .bind(version.project_id)
            .bind(version.author_id)
            .bind(timestamp())
            .bind(version.kind)
            .bind(version.label)
            .bind(joined_ids(editors))
            .bind(&snapshot.entrypoint)
            .bind(&snapshot.fingerprint)
            .execute(&mut *transaction)
            .await?;
            version_id
        }
    };
    snapshot::store_files(&mut transaction, version.project_id, &version_id, &snapshot.files).await?;
    transaction.commit().await?;

    super::retention::enforce_limit(state, version.project_id).await?;
    Ok(Some(version_id))
}

pub async fn save_when_leaving(state: &AppState, project_id: &str, user_id: &str) {
    if !super::settings::load(state).await.automatic_versions {
        return;
    }
    let result = match snapshot::capture(state, project_id).await {
        Ok(snapshot) => {
            let version = NewProjectVersion { project_id, author_id: user_id, kind: KIND_AUTO, label: None };
            save_version(state, version, &snapshot).await.map(|_| ())
        }
        Err(error) => Err(error),
    };
    if let Err(error) = result {
        tracing::warn!("could not save a version of project {project_id}: {error}");
    }
}
