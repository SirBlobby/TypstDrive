mod destinations;

use std::time::Duration;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use destinations::{Credentials, S3Location};
use crate::accounts::signed_in::SignedInUser;
use crate::db::sql;
use crate::security::sealed_secrets;
use crate::teams::membership;
use crate::AppState;

type ApiError = (StatusCode, String);

const SECRET_NAME: &str = "backup-secret";
const CHECK_INTERVAL: Duration = Duration::from_secs(60 * 60);
const MAX_TARGETS: i64 = 5;
const MAX_KEEP: i64 = 60;

#[derive(FromRow, Clone)]
struct TargetRow {
    id: String,
    account_id: String,
    name: String,
    kind: String,
    location: String,
    username: Option<String>,
    sealed_secret: Option<String>,
    schedule: String,
    keep_count: i64,
    last_run_at: Option<String>,
    last_status: Option<String>,
}

#[derive(Serialize)]
pub struct TargetView {
    id: String,
    account_id: String,
    owner_name: Option<String>,
    name: String,
    kind: String,
    location: String,
    username: Option<String>,
    schedule: String,
    keep_count: i64,
    last_run_at: Option<String>,
    last_status: Option<String>,
}

#[derive(Deserialize)]
pub struct TargetRequest {
    account_id: Option<String>,
    name: String,
    kind: String,
    location: String,
    username: String,
    secret: Option<String>,
    schedule: String,
    keep_count: i64,
}

const SELECT_TARGETS: &str = "SELECT id, account_id, name, kind, location, username, sealed_secret, schedule, keep_count, last_run_at, last_status FROM backup_targets";

fn internal_error(error: impl ToString) -> ApiError {
    crate::http::server_errors::hidden(error)
}

fn bad_request(message: impl Into<String>) -> ApiError {
    (StatusCode::BAD_REQUEST, message.into())
}

fn validate(request: &TargetRequest) -> Result<(), ApiError> {
    if request.name.trim().is_empty() || request.name.chars().count() > 60 {
        return Err(bad_request("Names are 1 to 60 characters"));
    }
    if !matches!(request.schedule.as_str(), "daily" | "weekly") {
        return Err(bad_request("Back up daily or weekly"));
    }
    if !(1..=MAX_KEEP).contains(&request.keep_count) {
        return Err(bad_request(format!("Keep between 1 and {MAX_KEEP} backups")));
    }
    match request.kind.as_str() {
        "s3" => {
            let location: S3Location = serde_json::from_str(&request.location).map_err(|_| bad_request("Fill in the bucket details"))?;
            if location.bucket.trim().is_empty() || !location.endpoint.starts_with("http") {
                return Err(bad_request("Fill in the endpoint and bucket"));
            }
            destinations::check_public(&location.endpoint).map_err(bad_request)
        }
        "webdav" => {
            if !request.location.starts_with("https://") && !request.location.starts_with("http://") {
                return Err(bad_request("The WebDAV folder must start with https://"));
            }
            destinations::check_public(&request.location).map_err(bad_request)
        }
        _ => Err(bad_request("Choose S3 or WebDAV")),
    }
}

async fn can_manage(state: &AppState, account_id: &str, user_id: &str) -> bool {
    account_id == user_id || membership(state, account_id, user_id).await.is_some_and(|role| role.can_change_content())
}

async fn managed_target(state: &AppState, id: &str, user_id: &str) -> Result<TargetRow, ApiError> {
    let row = sqlx::query_as::<_, TargetRow>(crate::db::sql_owned(format!("{SELECT_TARGETS} WHERE id = $1")))
        .bind(id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?
        .ok_or((StatusCode::NOT_FOUND, "Backup not found".to_string()))?;
    if can_manage(state, &row.account_id, user_id).await { Ok(row) } else { Err((StatusCode::NOT_FOUND, "Backup not found".to_string())) }
}

fn view(row: TargetRow, owner_name: Option<String>) -> TargetView {
    TargetView {
        id: row.id,
        account_id: row.account_id,
        owner_name,
        name: row.name,
        kind: row.kind,
        location: row.location,
        username: row.username,
        schedule: row.schedule,
        keep_count: row.keep_count,
        last_run_at: row.last_run_at,
        last_status: row.last_status,
    }
}

pub async fn list_targets(State(state): State<AppState>, SignedInUser(user_id): SignedInUser) -> Result<Json<Vec<TargetView>>, ApiError> {
    let teams = sqlx::query_as::<_, (String, String, String)>(sql(
        "SELECT teams.id, teams.name, team_members.role FROM teams INNER JOIN team_members ON team_members.team_id = teams.id WHERE team_members.user_id = $1",
    ))
    .bind(&user_id)
    .fetch_all(&state.db)
    .await
    .map_err(internal_error)?;
    let mut accounts = vec![(user_id.clone(), None)];
    accounts.extend(teams.into_iter().filter(|(_, _, role)| role != "viewer").map(|(id, name, _)| (id, Some(name))));
    let mut views = Vec::new();
    for (account_id, owner_name) in accounts {
        let rows = sqlx::query_as::<_, TargetRow>(crate::db::sql_owned(format!("{SELECT_TARGETS} WHERE account_id = $1 ORDER BY created_at")))
            .bind(&account_id)
            .fetch_all(&state.db)
            .await
            .map_err(internal_error)?;
        views.extend(rows.into_iter().map(|row| view(row, owner_name.clone())));
    }
    Ok(Json(views))
}

pub async fn create_target(State(state): State<AppState>, SignedInUser(user_id): SignedInUser, Json(request): Json<TargetRequest>) -> Result<StatusCode, ApiError> {
    validate(&request)?;
    let account_id = request.account_id.clone().filter(|id| !id.is_empty()).unwrap_or_else(|| user_id.clone());
    if !can_manage(&state, &account_id, &user_id).await {
        return Err((StatusCode::FORBIDDEN, "You cannot add backups there".to_string()));
    }
    let secret = request.secret.as_deref().filter(|secret| !secret.is_empty()).ok_or_else(|| bad_request("Enter the password or secret key"))?;
    let (count,) = sqlx::query_as::<_, (i64,)>(sql("SELECT CAST(COUNT(*) AS BIGINT) FROM backup_targets WHERE account_id = $1"))
        .bind(&account_id)
        .fetch_one(&state.db)
        .await
        .map_err(internal_error)?;
    if count >= MAX_TARGETS {
        return Err(bad_request(format!("There can be up to {MAX_TARGETS} backup places")));
    }
    sqlx::query(sql(
        "INSERT INTO backup_targets (id, account_id, name, kind, location, username, sealed_secret, schedule, keep_count, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
    ))
    .bind(Uuid::new_v4().to_string())
    .bind(&account_id)
    .bind(request.name.trim())
    .bind(&request.kind)
    .bind(&request.location)
    .bind(request.username.trim())
    .bind(sealed_secrets::seal(&state.key, SECRET_NAME, secret))
    .bind(&request.schedule)
    .bind(request.keep_count)
    .bind(crate::db::timestamp_now())
    .execute(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(StatusCode::CREATED)
}

pub async fn update_target(
    State(state): State<AppState>,
    SignedInUser(user_id): SignedInUser,
    Path(id): Path<String>,
    Json(request): Json<TargetRequest>,
) -> Result<StatusCode, ApiError> {
    let current = managed_target(&state, &id, &user_id).await?;
    validate(&request)?;
    let sealed = match request.secret.as_deref().filter(|secret| !secret.is_empty()) {
        Some(secret) => Some(sealed_secrets::seal(&state.key, SECRET_NAME, secret)),
        None => current.sealed_secret,
    };
    sqlx::query(sql(
        "UPDATE backup_targets SET name = $1, kind = $2, location = $3, username = $4, sealed_secret = $5, schedule = $6, keep_count = $7 WHERE id = $8",
    ))
    .bind(request.name.trim())
    .bind(&request.kind)
    .bind(&request.location)
    .bind(request.username.trim())
    .bind(sealed)
    .bind(&request.schedule)
    .bind(request.keep_count)
    .bind(&id)
    .execute(&state.db)
    .await
    .map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_target(State(state): State<AppState>, SignedInUser(user_id): SignedInUser, Path(id): Path<String>) -> Result<StatusCode, ApiError> {
    managed_target(&state, &id, &user_id).await?;
    sqlx::query(sql("DELETE FROM backup_targets WHERE id = $1")).bind(&id).execute(&state.db).await.map_err(internal_error)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn run_now(State(state): State<AppState>, SignedInUser(user_id): SignedInUser, Path(id): Path<String>) -> Result<StatusCode, ApiError> {
    let target = managed_target(&state, &id, &user_id).await?;
    tokio::spawn(async move { run_backup(&state, target).await });
    Ok(StatusCode::ACCEPTED)
}

async fn upload(state: &AppState, target: &TargetRow, file_name: &str, data: Vec<u8>) -> Result<(), String> {
    let secret = target
        .sealed_secret
        .as_deref()
        .and_then(|sealed| sealed_secrets::open(&state.key, SECRET_NAME, sealed))
        .ok_or("The saved password could not be read. Enter it again.")?;
    let credentials = Credentials { username: target.username.clone().unwrap_or_default(), secret };
    let keep = target.keep_count.max(1) as usize;
    match target.kind.as_str() {
        "s3" => {
            let location: S3Location = serde_json::from_str(&target.location).map_err(|error| error.to_string())?;
            destinations::upload_s3(&location, &credentials, file_name, data, keep).await
        }
        _ => destinations::upload_webdav(&target.location, &credentials, file_name, data, keep).await,
    }
}

async fn run_backup(state: &AppState, target: TargetRow) {
    let file_name = format!("{}{}.zip", destinations::FILE_PREFIX, chrono::Utc::now().format("%Y-%m-%d-%H%M%S"));
    let outcome = match crate::drive::downloads::drive_archive(state, &target.account_id).await {
        Ok(data) => upload(state, &target, &file_name, data).await,
        Err((_, message)) => Err(message),
    };
    let status = match &outcome {
        Ok(()) => format!("Saved {file_name}"),
        Err(error) => {
            tracing::warn!("Backup {} failed: {error}", target.name);
            format!("Failed: {}", error.chars().take(200).collect::<String>())
        }
    };
    let _ = sqlx::query(sql("UPDATE backup_targets SET last_run_at = $1, last_status = $2 WHERE id = $3"))
        .bind(crate::db::timestamp_now())
        .bind(status)
        .bind(&target.id)
        .execute(&state.db)
        .await;
}

fn is_due(target: &TargetRow) -> bool {
    let Some(last) = target.last_run_at.as_deref().and_then(|value| chrono::NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S").ok()) else {
        return true;
    };
    let gap = if target.schedule == "daily" { chrono::Duration::hours(23) } else { chrono::Duration::days(7) - chrono::Duration::hours(1) };
    chrono::Utc::now().naive_utc() - last >= gap
}

pub fn spawn_schedule(state: AppState) {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(CHECK_INTERVAL).await;
            let targets = sqlx::query_as::<_, TargetRow>(sql(SELECT_TARGETS)).fetch_all(&state.db).await.unwrap_or_default();
            for target in targets.into_iter().filter(is_due) {
                run_backup(&state, target).await;
            }
        }
    });
}
