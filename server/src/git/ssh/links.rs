use axum::http::StatusCode;

use super::{private_key_for, username_of};
use crate::drive::projects::project_role;
use crate::git::links::GitLink;
use crate::git::remote::{self, host_key_fingerprint, missing_ssh_key, SshAccess};
use crate::git::ApiError;
use crate::AppState;

const CREATE_SSH_KEY_FIRST: &str = "Create your SSH key in Settings, Git first.";
pub const NOT_LINKED_OVER_SSH: &str = "This repository is not linked over SSH";

pub fn ssh_access(link: &GitLink, viewer_id: &str) -> Result<Option<SshAccess>, ApiError> {
    if !link.url.is_ssh() {
        return Ok(None);
    }
    let (Some(key_user_id), Some(private_key)) = (&link.ssh_key_user_id, &link.ssh_private_key) else {
        return Err(missing_ssh_key());
    };
    let host_key = link.host_key.clone().ok_or((StatusCode::CONFLICT, "Check the Git server's key before linking.".to_string()))?;
    Ok(Some(SshAccess {
        private_key: private_key.clone(),
        host_key,
        key_user_name: link.ssh_key_user_name.clone().unwrap_or_else(|| "the key user".to_string()),
        caller_is_key_user: key_user_id == viewer_id,
    }))
}

pub async fn attach_ssh_key(state: &AppState, user_id: &str, link: &mut GitLink) -> Result<(), ApiError> {
    let private_key = private_key_for(state, user_id).await?.ok_or((StatusCode::BAD_REQUEST, CREATE_SSH_KEY_FIRST.to_string()))?;
    link.ssh_key_user_id = Some(user_id.to_string());
    link.ssh_key_user_name = username_of(state, user_id).await?;
    link.ssh_private_key = Some(private_key);
    Ok(())
}

pub async fn drop_key_without_owner_access(state: &AppState, link: &mut GitLink) {
    let Some(key_user_id) = link.ssh_key_user_id.clone() else {
        return;
    };
    if link.ssh_private_key.is_some() && !is_project_owner(state, &link.project_id, &key_user_id).await {
        link.ssh_private_key = None;
    }
}

async fn is_project_owner(state: &AppState, project_id: &str, user_id: &str) -> bool {
    matches!(project_role(state, project_id, &Some(user_id.to_string())).await, Some((_, role)) if role == "owner")
}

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

pub fn clean_host_key(host_key: &str) -> Result<String, ApiError> {
    let host_key = host_key.trim();
    if remote::is_host_key_line(host_key) && host_key_fingerprint(host_key).is_some() {
        Ok(host_key.to_string())
    } else {
        Err((StatusCode::BAD_REQUEST, "That is not a valid SSH server key".to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git::remote::Provider;
    use crate::git::repo_settings::RepoUrl;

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
        assert!(message.contains("can no longer be used"));
        link.ssh_key_user_id = None;
        assert!(ssh_access(&link, "alice").unwrap_err().1.contains("can no longer be used"));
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
