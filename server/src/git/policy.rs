use axum::{extract::State, http::StatusCode, Json};
use axum_extra::extract::cookie::SignedCookieJar;
use serde::{Deserialize, Serialize};

use super::remote::Provider;
use super::ApiError;
use crate::admin::site_settings::{load_settings, save_settings};
use crate::admin::users::require_admin;
use crate::AppState;

const ENABLED_KEY: &str = "git.enabled";
const GENERIC_HOSTS_KEY: &str = "git.generic_hosts_enabled";
const SSH_KEY: &str = "git.ssh_enabled";

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitPolicy {
    pub enabled: bool,
    pub generic_hosts_enabled: bool,
    #[serde(default = "default_true")]
    pub ssh_enabled: bool,
}

impl GitPolicy {
    pub fn check_enabled(&self) -> Result<(), ApiError> {
        if self.enabled {
            Ok(())
        } else {
            Err((StatusCode::FORBIDDEN, "Git sync is turned off on this server".to_string()))
        }
    }

    pub fn check_ssh_keys(&self) -> Result<(), ApiError> {
        self.check_enabled()?;
        if !self.ssh_enabled {
            return Err((StatusCode::FORBIDDEN, "SSH is turned off on this server".to_string()));
        }
        Ok(())
    }

    pub fn check_provider(&self, provider: Provider) -> Result<(), ApiError> {
        self.check_enabled()?;
        if provider == Provider::Generic && !self.generic_hosts_enabled {
            return Err((StatusCode::FORBIDDEN, "Only GitHub and GitLab repositories can be linked on this server".to_string()));
        }
        if provider == Provider::Ssh && !self.ssh_enabled {
            return Err((StatusCode::FORBIDDEN, "SSH is turned off on this server".to_string()));
        }
        Ok(())
    }
}

pub async fn load_policy(state: &AppState) -> GitPolicy {
    let settings = load_settings(state, "git.").await;
    let flag = |key: &str| settings.get(key).map(|value| value == "true").unwrap_or(true);
    GitPolicy { enabled: flag(ENABLED_KEY), generic_hosts_enabled: flag(GENERIC_HOSTS_KEY), ssh_enabled: flag(SSH_KEY) }
}

pub async fn own_policy(State(state): State<AppState>) -> Json<GitPolicy> {
    Json(load_policy(&state).await)
}

pub async fn get_policy(State(state): State<AppState>, jar: SignedCookieJar) -> Result<Json<GitPolicy>, ApiError> {
    require_admin(&state, &jar).await?;
    Ok(Json(load_policy(&state).await))
}

pub async fn update_policy(
    State(state): State<AppState>,
    jar: SignedCookieJar,
    client: crate::accounts::client_info::ClientInfo,
    Json(payload): Json<GitPolicy>,
) -> Result<Json<GitPolicy>, ApiError> {
    let admin_id = require_admin(&state, &jar).await?;
    let entries = [
        (ENABLED_KEY, payload.enabled.to_string()),
        (GENERIC_HOSTS_KEY, payload.generic_hosts_enabled.to_string()),
        (SSH_KEY, payload.ssh_enabled.to_string()),
    ];
    save_settings(&state, &entries)
        .await
        .map_err(crate::http::server_errors::hidden)?;

    crate::admin::audit::record(
        &state,
        &admin_id,
        &client,
        "settings.git",
        "",
        &format!("git sync {}, generic hosts {}, ssh {}", payload.enabled, payload.generic_hosts_enabled, payload.ssh_enabled),
    )
    .await;

    Ok(Json(load_policy(&state).await))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ssh_keys_need_git_and_ssh() {
        let policy = |enabled, ssh_enabled| GitPolicy { enabled, generic_hosts_enabled: true, ssh_enabled };
        assert!(policy(true, true).check_ssh_keys().is_ok());
        assert_eq!(policy(true, false).check_ssh_keys().unwrap_err().0, StatusCode::FORBIDDEN);
        assert_eq!(policy(false, true).check_ssh_keys().unwrap_err().0, StatusCode::FORBIDDEN);
    }

    #[test]
    fn ssh_provider_follows_ssh_setting() {
        let policy = |generic_hosts_enabled, ssh_enabled| GitPolicy { enabled: true, generic_hosts_enabled, ssh_enabled };
        assert_eq!(policy(true, false).check_provider(Provider::Ssh).unwrap_err().0, StatusCode::FORBIDDEN);
        assert!(policy(false, true).check_provider(Provider::Ssh).is_ok());
    }

    #[test]
    fn missing_ssh_flag_defaults_to_on() {
        let policy: GitPolicy = serde_json::from_str(r#"{"enabled":true,"generic_hosts_enabled":false}"#).unwrap();
        assert!(policy.ssh_enabled);
    }
}
