use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};

use super::{library, ApiError, FontScope};
use crate::accounts::signed_in::ActingAccount;
use crate::db::sql;
use crate::AppState;

#[derive(Deserialize)]
pub struct AvailableQuery {
    pub document_id: Option<String>,
    pub project_id: Option<String>,
}

#[derive(Serialize)]
pub struct FontGroup {
    pub label: &'static str,
    pub families: Vec<String>,
}

fn not_found() -> ApiError {
    (StatusCode::NOT_FOUND, "Not found".to_string())
}

async fn owner_of(state: &AppState, query: &AvailableQuery, acting_id: &str) -> Result<String, ApiError> {
    let viewer = Some(acting_id.to_string());
    if let Some(document_id) = &query.document_id {
        let (document, _) = crate::sharing::access::document_role(state, document_id, &viewer).await.ok_or_else(not_found)?;
        return Ok(document.owner_id);
    }
    if let Some(project_id) = &query.project_id {
        let (project, _) = crate::sharing::access::project_access(state, project_id, &viewer).await.ok_or_else(not_found)?;
        return Ok(project.owner_id);
    }
    Ok(acting_id.to_string())
}

async fn owner_label(state: &AppState, owner_id: &str, acting_id: &str) -> &'static str {
    if owner_id == acting_id {
        return "Your fonts";
    }
    let kind = sqlx::query_as::<_, (String,)>(sql("SELECT account_kind FROM users WHERE id = $1"))
        .bind(owner_id)
        .fetch_optional(&state.db)
        .await
        .ok()
        .flatten();
    match kind {
        Some((kind,)) if kind == "team" => "Team fonts",
        _ => "Owner's fonts",
    }
}

pub async fn available_fonts(
    State(state): State<AppState>,
    ActingAccount(acting_id): ActingAccount,
    Query(query): Query<AvailableQuery>,
) -> Result<Json<Vec<FontGroup>>, ApiError> {
    let owner_id = owner_of(&state, &query, &acting_id).await?;
    let owner_families = library::family_names(&state, &FontScope::Account(owner_id.clone())).await;
    let server_families = library::family_names(&state, &FontScope::Server).await;

    let mut groups = Vec::new();
    if !owner_families.is_empty() {
        groups.push(FontGroup { label: owner_label(&state, &owner_id, &acting_id).await, families: owner_families });
    }
    if !server_families.is_empty() {
        groups.push(FontGroup { label: "Server fonts", families: server_families });
    }
    Ok(Json(groups))
}
