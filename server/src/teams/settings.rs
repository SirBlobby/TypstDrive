use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum_extra::extract::cookie::SignedCookieJar;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use super::handlers::{account_name_for, clean_name, internal_error, session_user, team_summary, TeamSummary};
use super::{require_role, ApiError, TeamRole};
use crate::accounts::storage::{quota_for, usage_for, StorageUsage};
use crate::db::sql;
use crate::drive::folders::colors::normalized_color;
use crate::packages::handles;
use crate::AppState;

const MAX_DESCRIPTION_LENGTH: usize = 300;
const MAX_ICON_LENGTH: usize = 64;
const ICON_PREFIX: &str = "mdi:";

#[derive(Deserialize)]
pub struct TeamUpdateRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub default_role: Option<String>,
    pub namespace: Option<String>,
}

#[derive(Serialize)]
pub struct TeamOverview {
    pub usage: StorageUsage,
    pub quota_bytes: i64,
    pub documents: i64,
    pub projects: i64,
    pub files: i64,
    pub packages: i64,
}

#[derive(FromRow)]
struct StoredSettings {
    name: String,
    description: Option<String>,
    icon: Option<String>,
    color: Option<String>,
    default_role: Option<String>,
}

fn bad_request(message: impl Into<String>) -> ApiError {
    (StatusCode::BAD_REQUEST, message.into())
}

fn clean_description(description: &str) -> Result<Option<String>, ApiError> {
    let description = description.trim();
    if description.chars().count() > MAX_DESCRIPTION_LENGTH {
        return Err(bad_request(format!("The description can be at most {MAX_DESCRIPTION_LENGTH} characters")));
    }
    Ok((!description.is_empty()).then(|| description.to_string()))
}

fn clean_icon(icon: &str) -> Result<Option<String>, ApiError> {
    let icon = icon.trim();
    if icon.is_empty() {
        return Ok(None);
    }
    let is_icon_name = icon.len() <= MAX_ICON_LENGTH
        && icon.strip_prefix(ICON_PREFIX).is_some_and(|name| {
            !name.is_empty() && name.chars().all(|character| character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-')
        });
    if is_icon_name {
        Ok(Some(icon.to_string()))
    } else {
        Err(bad_request("Choose an icon from the list"))
    }
}

fn clean_default_role(role: &str) -> Result<Option<String>, ApiError> {
    match TeamRole::parse(role.trim()) {
        Some(role @ (TeamRole::Member | TeamRole::Viewer)) => Ok(Some(role.as_str().to_string())),
        _ => Err(bad_request("The default role must be member or viewer")),
    }
}

async fn stored_settings(state: &AppState, team_id: &str) -> Result<StoredSettings, ApiError> {
    sqlx::query_as::<_, StoredSettings>(sql("SELECT name, description, icon, color, default_role FROM teams WHERE id = $1"))
        .bind(team_id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?
        .ok_or((StatusCode::NOT_FOUND, "Team not found".to_string()))
}

fn apply_changes(mut settings: StoredSettings, changes: TeamUpdateRequest) -> Result<StoredSettings, ApiError> {
    if let Some(name) = changes.name {
        settings.name = clean_name(&name)?;
    }
    if let Some(description) = changes.description {
        settings.description = clean_description(&description)?;
    }
    if let Some(icon) = changes.icon {
        settings.icon = clean_icon(&icon)?;
    }
    if let Some(color) = changes.color {
        settings.color = normalized_color(Some(color))?;
    }
    if let Some(role) = changes.default_role {
        settings.default_role = clean_default_role(&role)?;
    }
    Ok(settings)
}

pub async fn update_team(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    Path(team_id): Path<String>,
    Json(payload): Json<TeamUpdateRequest>,
) -> Result<Json<TeamSummary>, ApiError> {
    let user_id = session_user(&jar)?;
    if !require_role(&state, &team_id, &user_id).await?.can_manage_members() {
        return Err((StatusCode::FORBIDDEN, "Only the owner and admins can change the team settings".to_string()));
    }

    let new_namespace = match payload.namespace.as_deref() {
        Some(requested) => handles::check_change(&state, &team_id, requested).await?,
        None => None,
    };
    let previous = stored_settings(&state, &team_id).await?;
    let previous_name = previous.name.clone();
    let settings = apply_changes(previous, payload)?;
    let new_account_name = if settings.name == previous_name {
        None
    } else {
        Some(account_name_for(&state, &settings.name, &team_id).await?)
    };

    let mut transaction = state.db.begin().await.map_err(internal_error)?;
    sqlx::query(sql("UPDATE teams SET name = $1, description = $2, icon = $3, color = $4, default_role = $5 WHERE id = $6"))
        .bind(&settings.name)
        .bind(&settings.description)
        .bind(&settings.icon)
        .bind(&settings.color)
        .bind(&settings.default_role)
        .bind(&team_id)
        .execute(&mut *transaction)
        .await
        .map_err(internal_error)?;
    if let Some(account_name) = new_account_name {
        sqlx::query(sql("UPDATE users SET username = $1 WHERE id = $2 AND account_kind = 'team'"))
            .bind(&account_name)
            .bind(&team_id)
            .execute(&mut *transaction)
            .await
            .map_err(internal_error)?;
    }
    if let Some(namespace) = new_namespace {
        handles::store(&mut transaction, &team_id, &namespace).await?;
    }
    transaction.commit().await.map_err(internal_error)?;

    Ok(Json(team_summary(&state, &team_id, &user_id).await?))
}

pub async fn team_overview(state: &AppState, team_id: &str) -> Result<TeamOverview, ApiError> {
    let (documents, projects, files, packages) = sqlx::query_as::<_, (i64, i64, i64, i64)>(sql(
        "SELECT CAST((SELECT COUNT(*) FROM documents WHERE owner_id = $1 AND deleted_at IS NULL) AS BIGINT), \
         CAST((SELECT COUNT(*) FROM projects WHERE owner_id = $2 AND deleted_at IS NULL) AS BIGINT), \
         CAST((SELECT COUNT(*) FROM files WHERE owner_id = $3 AND deleted_at IS NULL) AS BIGINT), \
         CAST((SELECT COUNT(*) FROM packages WHERE owner_id = $4) AS BIGINT)",
    ))
    .bind(team_id)
    .bind(team_id)
    .bind(team_id)
    .bind(team_id)
    .fetch_one(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(TeamOverview { usage: usage_for(state, team_id).await, quota_bytes: quota_for(state, team_id).await, documents, projects, files, packages })
}

#[cfg(test)]
mod tests {
    use super::{clean_default_role, clean_icon};

    #[test]
    fn only_icon_names_are_accepted() {
        assert_eq!(clean_icon("mdi:school-outline").unwrap().as_deref(), Some("mdi:school-outline"));
        assert_eq!(clean_icon(" ").unwrap(), None);
        assert!(clean_icon("mdi:").is_err());
        assert!(clean_icon("https://example.com/icon.svg").is_err());
        assert!(clean_icon("mdi:<script>").is_err());
    }

    #[test]
    fn new_members_cannot_be_admins_by_default() {
        assert_eq!(clean_default_role("viewer").unwrap().as_deref(), Some("viewer"));
        assert!(clean_default_role("admin").is_err());
        assert!(clean_default_role("owner").is_err());
    }
}
