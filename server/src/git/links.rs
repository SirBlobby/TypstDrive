use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};

use super::access::editable_project;
use super::accounts::{self, attach_saved_account};
use super::file_rules::FileRules;
use super::import::{import_repository, preview_import, ImportPreview};
use super::local_files;
use super::locks::lock_project;
use super::policy::load_policy;
use super::rate_limit::check_rate;
use super::remote::{self, host_key_fingerprint, Provider, RemoteRepo, ScannedHostKey, SshAccess};
use super::repo_settings::{clean_branch, clean_excluded_paths, clean_folder, clean_token, clean_username, RepoUrl};
use super::{internal_error, snapshot, ssh_keys, ApiError};
use crate::accounts::signed_in::SignedInUser;
use crate::db::sql;
use crate::sealed_secrets;
use crate::AppState;

const MISSING_SSH_KEY: &str = "This repository was linked with an SSH key that no longer exists. A project owner can switch the link to their own key in the link settings.";
const CREATE_SSH_KEY_FIRST: &str = "Create your SSH key in Settings, Git first.";
const NOT_LINKED_OVER_SSH: &str = "This repository is not linked over SSH";

#[derive(sqlx::FromRow)]
struct LinkRow {
    project_id: String,
    provider: String,
    repo_url: String,
    branch: String,
    folder: String,
    username: Option<String>,
    token_sealed: Option<String>,
    excluded_paths: Option<String>,
    base_commit: Option<String>,
    last_synced_at: Option<String>,
    created_by_name: Option<String>,
    account_id: Option<String>,
    account_owner: Option<String>,
    account_username: Option<String>,
    account_token_sealed: Option<String>,
    host_key: Option<String>,
    ssh_key_user_id: Option<String>,
    ssh_key_user_name: Option<String>,
    ssh_private_key_sealed: Option<String>,
}

fn link_token_name(project_id: &str) -> String {
    format!("git_link:{project_id}")
}

pub struct GitLink {
    pub project_id: String,
    pub provider: Provider,
    pub url: RepoUrl,
    pub branch: String,
    pub folder: String,
    pub username: Option<String>,
    pub token: Option<String>,
    pub account_id: Option<String>,
    pub account_username: Option<String>,
    pub excluded_paths: Vec<String>,
    pub base_commit: Option<String>,
    pub last_synced_at: Option<String>,
    pub created_by_name: Option<String>,
    pub host_key: Option<String>,
    pub ssh_key_user_id: Option<String>,
    pub ssh_key_user_name: Option<String>,
    pub ssh_private_key: Option<String>,
}

#[derive(Serialize)]
pub struct LinkView {
    pub provider: &'static str,
    pub repo_url: String,
    pub branch: String,
    pub folder: String,
    pub username: Option<String>,
    pub has_token: bool,
    pub can_push: bool,
    pub account_username: Option<String>,
    pub excluded_paths: Vec<String>,
    pub base_commit: Option<String>,
    pub last_synced_at: Option<String>,
    pub created_by_name: Option<String>,
    pub can_manage: bool,
    pub host_key_fingerprint: Option<String>,
    pub ssh_key_user_name: Option<String>,
    pub ssh_key_is_mine: bool,
    pub ssh_key_missing: bool,
}

#[derive(Serialize)]
pub struct LinkStatus {
    pub enabled: bool,
    pub generic_hosts_enabled: bool,
    pub ssh_enabled: bool,
    pub link: Option<LinkView>,
}

#[derive(Deserialize)]
pub struct LinkRequest {
    pub provider: Option<String>,
    pub repo_url: String,
    pub branch: String,
    pub folder: Option<String>,
    pub username: Option<String>,
    pub token: Option<String>,
    pub excluded_paths: Option<Vec<String>>,
    pub replace_project_files: Option<bool>,
    pub host_key: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdateLinkRequest {
    pub token: Option<String>,
    pub use_account: Option<bool>,
    pub username: Option<String>,
    pub excluded_paths: Option<Vec<String>>,
    pub use_ssh_key: Option<bool>,
    pub host_key: Option<String>,
}

impl GitLink {
    pub fn rules(&self) -> FileRules {
        FileRules::new(self.excluded_paths.clone())
    }

    pub fn remote(&self, viewer_id: &str) -> Result<RemoteRepo, ApiError> {
        Ok(RemoteRepo {
            provider: self.provider,
            url: self.url.clone(),
            branch: self.branch.clone(),
            folder: self.folder.clone(),
            username: self.username.clone(),
            token: self.token.clone(),
            cache_name: self.project_id.clone(),
            ssh: ssh_access(self, viewer_id)?,
        })
    }

    pub fn view(&self, can_manage: bool, viewer_id: &str) -> LinkView {
        let is_ssh = self.url.is_ssh();
        let ssh_key_missing = is_ssh && (self.ssh_key_user_id.is_none() || self.ssh_private_key.is_none());
        LinkView {
            provider: self.provider.as_str(),
            repo_url: self.url.text.clone(),
            branch: self.branch.clone(),
            folder: self.folder.clone(),
            username: self.username.clone(),
            has_token: self.token.is_some(),
            can_push: self.token.is_some() || (is_ssh && !ssh_key_missing),
            account_username: self.account_username.clone(),
            excluded_paths: self.excluded_paths.clone(),
            base_commit: self.base_commit.clone(),
            last_synced_at: self.last_synced_at.clone(),
            created_by_name: self.created_by_name.clone(),
            can_manage,
            host_key_fingerprint: self.host_key.as_deref().and_then(host_key_fingerprint),
            ssh_key_user_name: self.ssh_key_user_name.clone(),
            ssh_key_is_mine: is_ssh && self.ssh_key_user_id.as_deref() == Some(viewer_id),
            ssh_key_missing,
        }
    }
}

pub fn ssh_access(link: &GitLink, viewer_id: &str) -> Result<Option<SshAccess>, ApiError> {
    if !link.url.is_ssh() {
        return Ok(None);
    }
    let (Some(key_user_id), Some(private_key)) = (&link.ssh_key_user_id, &link.ssh_private_key) else {
        return Err((StatusCode::CONFLICT, MISSING_SSH_KEY.to_string()));
    };
    let host_key = link.host_key.clone().ok_or((StatusCode::CONFLICT, "Check the Git server's key before linking.".to_string()))?;
    Ok(Some(SshAccess {
        private_key: private_key.clone(),
        host_key,
        key_user_name: link.ssh_key_user_name.clone().unwrap_or_else(|| "the key user".to_string()),
        caller_is_key_user: key_user_id == viewer_id,
    }))
}

/// Scans only to show the key during the repository check; links are created from the key the user confirmed.
pub async fn ensure_host_key(link: &mut GitLink) -> Result<(), ApiError> {
    if link.url.is_ssh() && link.host_key.is_none() {
        link.host_key = Some(remote::scan_host_key(&link.url).await?.host_key);
    }
    Ok(())
}

pub fn require_host_key(link: &GitLink) -> Result<(), ApiError> {
    if link.url.is_ssh() && link.host_key.is_none() {
        return Err((StatusCode::BAD_REQUEST, "Check the repository before importing it.".to_string()));
    }
    Ok(())
}

pub fn take_over_ssh(link: &mut GitLink, user_id: &str, private_key: Option<String>) -> Result<(), ApiError> {
    if !link.url.is_ssh() {
        return Err((StatusCode::BAD_REQUEST, NOT_LINKED_OVER_SSH.to_string()));
    }
    let private_key = private_key.ok_or((StatusCode::BAD_REQUEST, CREATE_SSH_KEY_FIRST.to_string()))?;
    link.ssh_key_user_id = Some(user_id.to_string());
    link.ssh_private_key = Some(private_key);
    Ok(())
}

fn clean_host_key(host_key: &str) -> Result<String, ApiError> {
    let host_key = host_key.trim();
    if remote::is_host_key_line(host_key) && host_key_fingerprint(host_key).is_some() {
        Ok(host_key.to_string())
    } else {
        Err((StatusCode::BAD_REQUEST, "That is not a valid SSH server key".to_string()))
    }
}

fn split_paths(stored: Option<String>) -> Vec<String> {
    stored.unwrap_or_default().lines().map(str::to_string).filter(|line| !line.is_empty()).collect()
}

fn link_from_row(state: &AppState, row: LinkRow) -> Result<GitLink, ApiError> {
    let broken = || (StatusCode::INTERNAL_SERVER_ERROR, "The saved Git link is damaged. Unlink and link the repository again.".to_string());
    let token = match (&row.account_id, row.account_owner, row.account_token_sealed) {
        (Some(account_id), Some(owner), Some(sealed)) => sealed_secrets::open(&state.key, &accounts::token_name(&owner, account_id), &sealed),
        _ => row.token_sealed.and_then(|sealed| sealed_secrets::open(&state.key, &link_token_name(&row.project_id), &sealed)),
    };
    // A key that no longer opens (for example after COOKIE_SECRET changed) counts as missing.
    let ssh_private_key = match (&row.ssh_key_user_id, row.ssh_private_key_sealed) {
        (Some(key_user_id), Some(sealed)) => sealed_secrets::open(&state.key, &ssh_keys::key_name(key_user_id), &sealed),
        _ => None,
    };
    Ok(GitLink {
        provider: Provider::parse(&row.provider).ok_or_else(broken)?,
        url: RepoUrl::parse_any(&row.repo_url).map_err(|_| broken())?,
        token,
        account_username: row.account_id.as_ref().and(row.account_username),
        account_id: row.account_id,
        excluded_paths: split_paths(row.excluded_paths),
        project_id: row.project_id,
        branch: row.branch,
        folder: row.folder,
        username: row.username,
        base_commit: row.base_commit,
        last_synced_at: row.last_synced_at,
        created_by_name: row.created_by_name,
        host_key: row.host_key,
        ssh_key_user_id: row.ssh_key_user_id,
        ssh_key_user_name: row.ssh_key_user_name,
        ssh_private_key,
    })
}

pub async fn load_link(state: &AppState, project_id: &str) -> Result<Option<GitLink>, ApiError> {
    let row = sqlx::query_as::<_, LinkRow>(sql(
        "SELECT l.project_id, l.provider, l.repo_url, l.branch, l.folder, l.username, l.token_sealed, l.excluded_paths, l.base_commit, l.last_synced_at, \
         u.username AS created_by_name, a.id AS account_id, a.user_id AS account_owner, a.username AS account_username, a.token_sealed AS account_token_sealed, \
         l.host_key, l.ssh_key_user_id, k_user.username AS ssh_key_user_name, k.private_key_sealed AS ssh_private_key_sealed \
         FROM git_links l LEFT JOIN users u ON u.id = l.created_by LEFT JOIN git_accounts a ON a.id = l.account_id \
         LEFT JOIN users k_user ON k_user.id = l.ssh_key_user_id LEFT JOIN ssh_keys k ON k.user_id = l.ssh_key_user_id WHERE l.project_id = $1",
    ))
    .bind(project_id)
    .fetch_optional(&state.db)
    .await
    .map_err(internal_error)?;
    row.map(|row| link_from_row(state, row)).transpose()
}

pub async fn require_link(state: &AppState, project_id: &str) -> Result<GitLink, ApiError> {
    load_link(state, project_id)
        .await?
        .ok_or((StatusCode::NOT_FOUND, "This project is not linked to a Git repository".to_string()))
}

fn link_from_request(project_id: &str, payload: &LinkRequest) -> Result<GitLink, ApiError> {
    let url = RepoUrl::parse_any(&payload.repo_url)?;
    let provider = match payload.provider.as_deref().filter(|provider| !provider.is_empty() && *provider != "auto") {
        Some(provider) => Provider::parse(provider).ok_or((StatusCode::BAD_REQUEST, "Unknown Git host type".to_string()))?,
        None => Provider::detect(&url),
    };
    remote::check_address(provider, &url)?;
    let host_key = match payload.host_key.as_deref().filter(|host_key| url.is_ssh() && !host_key.trim().is_empty()) {
        Some(host_key) => Some(clean_host_key(host_key)?),
        None => None,
    };
    Ok(GitLink {
        project_id: project_id.to_string(),
        provider,
        url,
        branch: clean_branch(&payload.branch)?,
        folder: clean_folder(payload.folder.as_deref().unwrap_or_default())?,
        username: clean_username(payload.username.as_deref()),
        token: clean_token(payload.token.as_deref()),
        account_id: None,
        account_username: None,
        excluded_paths: clean_excluded_paths(payload.excluded_paths.as_deref().unwrap_or_default())?,
        base_commit: None,
        last_synced_at: None,
        created_by_name: None,
        host_key,
        ssh_key_user_id: None,
        ssh_key_user_name: None,
        ssh_private_key: None,
    })
}

async fn username_of(state: &AppState, user_id: &str) -> Result<Option<String>, ApiError> {
    let row = sqlx::query_as::<_, (String,)>(sql("SELECT username FROM users WHERE id = $1"))
        .bind(user_id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(row.map(|(username,)| username))
}

pub(super) async fn link_for_user(state: &AppState, project_id: &str, payload: &LinkRequest, user_id: &str) -> Result<GitLink, ApiError> {
    let mut link = link_from_request(project_id, payload)?;
    if link.url.is_ssh() {
        let private_key = ssh_keys::private_key_for(state, user_id).await?.ok_or((StatusCode::BAD_REQUEST, CREATE_SSH_KEY_FIRST.to_string()))?;
        link.ssh_key_user_id = Some(user_id.to_string());
        link.ssh_key_user_name = username_of(state, user_id).await?;
        link.ssh_private_key = Some(private_key);
    } else {
        attach_saved_account(state, user_id, &mut link).await?;
    }
    Ok(link)
}

fn sealed_link_token(state: &AppState, link: &GitLink) -> Option<String> {
    match (&link.account_id, &link.token) {
        (None, Some(token)) => Some(sealed_secrets::seal(&state.key, &link_token_name(&link.project_id), token)),
        _ => None,
    }
}

pub(super) async fn save_new_link(state: &AppState, link: &GitLink, user_id: &str) -> Result<(), ApiError> {
    sqlx::query(sql(
        "INSERT INTO git_links (project_id, created_by, provider, repo_url, branch, folder, username, token_sealed, account_id, excluded_paths, host_key, ssh_key_user_id) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
    ))
    .bind(&link.project_id)
    .bind(user_id)
    .bind(link.provider.as_str())
    .bind(&link.url.text)
    .bind(&link.branch)
    .bind(&link.folder)
    .bind(&link.username)
    .bind(sealed_link_token(state, link))
    .bind(&link.account_id)
    .bind(link.excluded_paths.join("\n"))
    .bind(&link.host_key)
    .bind(&link.ssh_key_user_id)
    .execute(&state.db)
    .await
    .map_err(|_| (StatusCode::CONFLICT, "This project is already linked to a Git repository".to_string()))?;
    Ok(())
}

pub(super) async fn delete_link_rows(state: &AppState, project_id: &str) -> Result<(), ApiError> {
    snapshot::clear(state, project_id).await?;
    sqlx::query(sql("DELETE FROM git_links WHERE project_id = $1"))
        .bind(project_id)
        .execute(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(())
}

pub async fn link_status(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    SignedInUser(user_id): SignedInUser,
) -> Result<Json<LinkStatus>, ApiError> {
    let access = editable_project(&state, &project_id, &user_id).await?;
    let policy = load_policy(&state).await;
    let link = load_link(&state, &project_id).await?;
    Ok(Json(LinkStatus {
        enabled: policy.enabled,
        generic_hosts_enabled: policy.generic_hosts_enabled,
        ssh_enabled: policy.ssh_enabled,
        link: link.map(|link| link.view(access.is_owner, &user_id)),
    }))
}

pub async fn preview_link(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    SignedInUser(user_id): SignedInUser,
    Json(payload): Json<LinkRequest>,
) -> Result<Json<ImportPreview>, ApiError> {
    let access = editable_project(&state, &project_id, &user_id).await?;
    access.require_owner()?;
    let mut link = link_for_user(&state, &project_id, &payload, &user_id).await?;
    load_policy(&state).await.check_provider(link.provider)?;
    check_rate(&user_id)?;
    let _guard = lock_project(&project_id)?;
    ensure_host_key(&mut link).await?;
    let local = local_files::load(&state, &project_id, &link.rules()).await?;
    let (preview, _) = preview_import(&state, &access.project.owner_id, &user_id, &local, &link, payload.replace_project_files.unwrap_or(true)).await?;
    Ok(Json(preview))
}

pub async fn create_link(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    SignedInUser(user_id): SignedInUser,
    Json(payload): Json<LinkRequest>,
) -> Result<Json<LinkStatus>, ApiError> {
    let access = editable_project(&state, &project_id, &user_id).await?;
    access.require_owner()?;
    let link = link_for_user(&state, &project_id, &payload, &user_id).await?;
    require_host_key(&link)?;
    let policy = load_policy(&state).await;
    policy.check_provider(link.provider)?;
    check_rate(&user_id)?;
    let _guard = lock_project(&project_id)?;
    if load_link(&state, &project_id).await?.is_some() {
        return Err((StatusCode::CONFLICT, "This project is already linked to a Git repository".to_string()));
    }

    let replace_project_files = payload.replace_project_files.unwrap_or(true);
    let local = local_files::load(&state, &project_id, &link.rules()).await?;
    let (preview, entries) = preview_import(&state, &access.project.owner_id, &user_id, &local, &link, replace_project_files).await?;
    save_new_link(&state, &link, &user_id).await?;
    if let Err(error) = import_repository(&state, &access.project, &link, &preview.commit, entries, replace_project_files, &user_id).await {
        let _ = delete_link_rows(&state, &project_id).await;
        return Err(error);
    }

    let link = require_link(&state, &project_id).await?;
    Ok(Json(LinkStatus {
        enabled: policy.enabled,
        generic_hosts_enabled: policy.generic_hosts_enabled,
        ssh_enabled: policy.ssh_enabled,
        link: Some(link.view(true, &user_id)),
    }))
}

pub async fn update_link(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    SignedInUser(user_id): SignedInUser,
    Json(payload): Json<UpdateLinkRequest>,
) -> Result<Json<LinkView>, ApiError> {
    let access = editable_project(&state, &project_id, &user_id).await?;
    access.require_owner()?;
    let _guard = lock_project(&project_id)?;
    let mut link = require_link(&state, &project_id).await?;

    if let Some(token) = &payload.token {
        link.token = clean_token(Some(token));
        link.account_id = None;
        link.account_username = None;
    }
    if payload.use_account == Some(true) {
        link.token = None;
        if !attach_saved_account(&state, &user_id, &mut link).await? {
            return Err((StatusCode::BAD_REQUEST, format!("You have no saved account for {}. Add one in Settings, Git.", link.url.web_base())));
        }
    }
    if let Some(username) = &payload.username {
        link.username = clean_username(Some(username));
    }
    if let Some(excluded_paths) = &payload.excluded_paths {
        link.excluded_paths = clean_excluded_paths(excluded_paths)?;
    }
    if payload.use_ssh_key == Some(true) {
        take_over_ssh(&mut link, &user_id, ssh_keys::private_key_for(&state, &user_id).await?)?;
    }
    if let Some(host_key) = &payload.host_key {
        if !link.url.is_ssh() {
            return Err((StatusCode::BAD_REQUEST, NOT_LINKED_OVER_SSH.to_string()));
        }
        link.host_key = Some(clean_host_key(host_key)?);
    }

    sqlx::query(sql(
        "UPDATE git_links SET username = $1, token_sealed = $2, account_id = $3, excluded_paths = $4, host_key = $5, ssh_key_user_id = $6 WHERE project_id = $7",
    ))
    .bind(&link.username)
    .bind(sealed_link_token(&state, &link))
    .bind(&link.account_id)
    .bind(link.excluded_paths.join("\n"))
    .bind(&link.host_key)
    .bind(&link.ssh_key_user_id)
    .bind(&project_id)
    .execute(&state.db)
    .await
    .map_err(internal_error)?;
    let link = require_link(&state, &project_id).await?;
    Ok(Json(link.view(true, &user_id)))
}

pub async fn scan_link_host_key(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    SignedInUser(user_id): SignedInUser,
) -> Result<Json<ScannedHostKey>, ApiError> {
    let access = editable_project(&state, &project_id, &user_id).await?;
    access.require_owner()?;
    let link = require_link(&state, &project_id).await?;
    if !link.url.is_ssh() {
        return Err((StatusCode::BAD_REQUEST, NOT_LINKED_OVER_SSH.to_string()));
    }
    check_rate(&user_id)?;
    load_policy(&state).await.check_provider(link.provider)?;
    Ok(Json(remote::scan_host_key(&link.url).await?))
}

pub async fn delete_link(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    SignedInUser(user_id): SignedInUser,
) -> Result<StatusCode, ApiError> {
    let access = editable_project(&state, &project_id, &user_id).await?;
    access.require_owner()?;
    let _guard = lock_project(&project_id)?;
    delete_link_rows(&state, &project_id).await?;
    remote::forget_cache(&project_id);
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOST_KEY: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIIpFG0X3E+eJoxyXSLu2TMTPOZ4+y/BIJmha59nGhWuT";

    fn https_link() -> GitLink {
        GitLink {
            project_id: "project".to_string(),
            provider: Provider::Generic,
            url: RepoUrl::parse_any("https://git.example.com/owner/repo").unwrap(),
            branch: "main".to_string(),
            folder: String::new(),
            username: None,
            token: None,
            account_id: None,
            account_username: None,
            excluded_paths: Vec::new(),
            base_commit: None,
            last_synced_at: None,
            created_by_name: Some("alice".to_string()),
            host_key: None,
            ssh_key_user_id: None,
            ssh_key_user_name: None,
            ssh_private_key: None,
        }
    }

    fn ssh_link() -> GitLink {
        GitLink {
            provider: Provider::Ssh,
            url: RepoUrl::parse_any("git@git.example.com:owner/repo.git").unwrap(),
            host_key: Some(HOST_KEY.to_string()),
            ssh_key_user_id: Some("alice".to_string()),
            ssh_key_user_name: Some("alice".to_string()),
            ssh_private_key: Some("ALICEKEY\n".to_string()),
            ..https_link()
        }
    }

    #[test]
    fn ssh_access_reports_missing_key() {
        let mut link = ssh_link();
        link.ssh_private_key = None;
        let (status, message) = ssh_access(&link, "alice").unwrap_err();
        assert_eq!(status, StatusCode::CONFLICT);
        assert!(message.contains("no longer exists"));
        link.ssh_key_user_id = None;
        assert!(ssh_access(&link, "alice").unwrap_err().1.contains("no longer exists"));
    }

    #[test]
    fn ssh_access_tells_whether_the_caller_owns_the_key() {
        assert!(ssh_access(&ssh_link(), "alice").unwrap().unwrap().caller_is_key_user);
        assert!(!ssh_access(&ssh_link(), "bob").unwrap().unwrap().caller_is_key_user);
        assert!(ssh_access(&https_link(), "alice").unwrap().is_none());
    }

    #[test]
    fn requires_confirmed_host_key_for_ssh() {
        let mut link = ssh_link();
        link.host_key = None;
        assert_eq!(require_host_key(&link).unwrap_err().0, StatusCode::BAD_REQUEST);
        assert!(require_host_key(&ssh_link()).is_ok());
        assert!(require_host_key(&https_link()).is_ok());
    }

    #[test]
    fn takes_over_ssh_links_without_touching_sync_state() {
        let mut link = ssh_link();
        link.base_commit = Some("a".repeat(40));
        take_over_ssh(&mut link, "bob", Some("BOBKEY\n".into())).unwrap();
        assert_eq!(link.ssh_key_user_id.as_deref(), Some("bob"));
        assert_eq!(link.base_commit, Some("a".repeat(40)));
        assert_eq!(link.host_key, ssh_link().host_key);
        assert!(take_over_ssh(&mut ssh_link(), "bob", None).is_err());
        assert!(take_over_ssh(&mut https_link(), "bob", Some("K".into())).is_err());
    }

    #[test]
    fn views_tell_whose_key_is_used() {
        let view = ssh_link().view(true, "alice");
        assert!(view.ssh_key_is_mine && !view.ssh_key_missing);
        assert!(view.host_key_fingerprint.is_some());
        assert!(!ssh_link().view(true, "bob").ssh_key_is_mine);
    }

    #[test]
    fn views_tell_whether_pushing_works() {
        assert!(ssh_link().view(true, "bob").can_push);
        let mut missing = ssh_link();
        missing.ssh_private_key = None;
        assert!(!missing.view(true, "alice").can_push);
        assert!(!https_link().view(true, "alice").can_push);
        let with_token = GitLink { token: Some("token".to_string()), ..https_link() };
        assert!(with_token.view(true, "alice").can_push);
    }
}
