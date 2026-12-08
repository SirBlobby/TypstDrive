pub mod handlers;
pub mod links;

use axum::http::StatusCode;
use serde::Serialize;
use ssh_key::rand_core::OsRng;
use ssh_key::{Algorithm, HashAlg, LineEnding, PrivateKey};

use super::{internal_error, ApiError};
use crate::db::sql;
use crate::security::sealed_secrets;
use crate::AppState;

#[derive(Serialize)]
pub struct SshKeyView {
    pub public_key: String,
    pub fingerprint: String,
    pub created_at: String,
}

pub struct GeneratedKey {
    pub public_key: String,
    pub fingerprint: String,
    pub private_key: String,
}

pub fn key_name(user_id: &str) -> String {
    format!("ssh_key:{user_id}")
}

pub fn generate(comment: &str) -> Result<GeneratedKey, ApiError> {
    let failed = |_| (StatusCode::INTERNAL_SERVER_ERROR, "Could not generate an SSH key".to_string());
    let mut key = PrivateKey::random(&mut OsRng, Algorithm::Ed25519).map_err(failed)?;
    key.set_comment(comment);
    let private_key = key.to_openssh(LineEnding::LF).map_err(failed)?.to_string();
    let public_key = key.public_key().to_openssh().map_err(failed)?;
    let fingerprint = key.public_key().fingerprint(HashAlg::Sha256).to_string();
    Ok(GeneratedKey { public_key, fingerprint, private_key })
}

pub async fn private_key_for(state: &AppState, user_id: &str) -> Result<Option<String>, ApiError> {
    let row = sqlx::query_as::<_, (String,)>(sql("SELECT private_key_sealed FROM ssh_keys WHERE user_id = $1"))
        .bind(user_id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(row.and_then(|(sealed,)| sealed_secrets::open(&state.key, &key_name(user_id), &sealed)))
}

pub async fn username_of(state: &AppState, user_id: &str) -> Result<Option<String>, ApiError> {
    let row = sqlx::query_as::<_, (String,)>(sql("SELECT username FROM users WHERE id = $1"))
        .bind(user_id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(row.map(|(username,)| username))
}

fn site_host() -> Option<String> {
    let url = crate::http::site_url::public_url()?;
    let rest = url.split_once("://")?.1;
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority.rsplit('@').next()?;
    let host = host.rsplit_once(':').filter(|(_, port)| port.chars().all(|character| character.is_ascii_digit())).map_or(host, |(name, _)| name);
    (!host.is_empty()).then(|| host.to_string())
}

async fn key_comment(state: &AppState, user_id: &str) -> Result<String, ApiError> {
    let username = username_of(state, user_id).await?.unwrap_or_default();
    Ok(comment_text(&username, site_host().as_deref()))
}

fn comment_text(username: &str, host: Option<&str>) -> String {
    let username: String = username.chars().filter(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-')).collect();
    match host {
        Some(host) => format!("typserif-{username}@{host}"),
        None => format!("typserif-{username}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_ed25519_keys() {
        let key = generate("typserif-alice@drive.example").unwrap();
        assert!(key.public_key.starts_with("ssh-ed25519 "));
        assert!(key.public_key.ends_with(" typserif-alice@drive.example"));
        assert!(key.fingerprint.starts_with("SHA256:"));
        assert!(key.private_key.starts_with("-----BEGIN OPENSSH PRIVATE KEY-----"));
        assert!(key.private_key.ends_with('\n'));
        let parsed = PrivateKey::from_openssh(&key.private_key).unwrap();
        assert_eq!(parsed.public_key().fingerprint(HashAlg::Sha256).to_string(), key.fingerprint);
        assert_ne!(generate("x").unwrap().private_key, key.private_key);
    }

    #[test]
    fn keeps_key_comments_on_one_word() {
        assert_eq!(comment_text("alice.b_c-1", Some("drive.example")), "typserif-alice.b_c-1@drive.example");
        assert_eq!(comment_text("eve\nssh-ed25519 AAAA x@y", None), "typserif-evessh-ed25519AAAAxy");
        let key = generate(&comment_text("bad name\r\n", Some("drive.example"))).unwrap();
        assert_eq!(key.public_key.split(' ').count(), 3);
        assert!(!key.public_key.contains('\n'));
    }

    #[test]
    fn binds_sealed_keys_to_their_owner() {
        let state_key = axum_extra::extract::cookie::Key::generate();
        let sealed = sealed_secrets::seal(&state_key, &key_name("alice"), "PRIVATE");
        assert_eq!(sealed_secrets::open(&state_key, &key_name("alice"), &sealed).as_deref(), Some("PRIVATE"));
        assert_eq!(sealed_secrets::open(&state_key, &key_name("mallory"), &sealed), None);
    }

    #[test]
    fn key_view_never_carries_the_private_key() {
        let key = generate("x").unwrap();
        let view = SshKeyView { public_key: key.public_key, fingerprint: key.fingerprint, created_at: String::new() };
        let json = serde_json::to_string(&view).unwrap();
        assert!(!json.contains("PRIVATE KEY"));
    }
}
