use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use serde::Serialize;
use ssh_key::rand_core::OsRng;
use ssh_key::{Algorithm, HashAlg, LineEnding, PrivateKey};

use super::policy::load_policy;
use super::rate_limit::check_rate;
use super::{internal_error, ApiError};
use crate::accounts::signed_in::SignedInUser;
use crate::db::sql;
use crate::sealed_secrets;
use crate::AppState;

type KeyRow = (String, String, String);

#[derive(Clone, Copy)]
enum KeyAction {
    View,
    Create,
    Delete,
}

fn requires_ssh_enabled(action: KeyAction) -> bool {
    matches!(action, KeyAction::Create)
}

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

async fn key_comment(state: &AppState, user_id: &str) -> Result<String, ApiError> {
    let (username,) = sqlx::query_as::<_, (String,)>(sql("SELECT username FROM users WHERE id = $1"))
        .bind(user_id)
        .fetch_one(&state.db)
        .await
        .map_err(internal_error)?;
    let host = crate::site_url::public_url().and_then(|url| {
        let rest = url.split_once("://")?.1;
        let authority = rest.split(['/', '?', '#']).next()?;
        let host = authority.rsplit('@').next()?;
        let host = host.rsplit_once(':').filter(|(_, port)| port.chars().all(|c| c.is_ascii_digit())).map_or(host, |(name, _)| name);
        (!host.is_empty()).then(|| host.to_string())
    });
    Ok(comment_text(&username, host.as_deref()))
}

// The comment ends the one-line public key, so a space or newline in a username would break it.
fn comment_text(username: &str, host: Option<&str>) -> String {
    let username: String = username.chars().filter(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-')).collect();
    match host {
        Some(host) => format!("typstdrive-{username}@{host}"),
        None => format!("typstdrive-{username}"),
    }
}

pub async fn get_key(State(state): State<AppState>, SignedInUser(user_id): SignedInUser) -> Result<Json<Option<SshKeyView>>, ApiError> {
    debug_assert!(!requires_ssh_enabled(KeyAction::View));
    let row = sqlx::query_as::<_, KeyRow>(sql("SELECT public_key, fingerprint, created_at FROM ssh_keys WHERE user_id = $1"))
        .bind(&user_id)
        .fetch_optional(&state.db)
        .await
        .map_err(internal_error)?;
    Ok(Json(row.map(|(public_key, fingerprint, created_at)| SshKeyView { public_key, fingerprint, created_at })))
}

pub async fn create_key(State(state): State<AppState>, SignedInUser(user_id): SignedInUser) -> Result<Json<SshKeyView>, ApiError> {
    if requires_ssh_enabled(KeyAction::Create) {
        load_policy(&state).await.check_ssh_keys()?;
    }
    check_rate(&user_id)?;
    let key = generate(&key_comment(&state, &user_id).await?)?;
    let sealed = sealed_secrets::seal(&state.key, &key_name(&user_id), &key.private_key);

    let mut transaction = state.db.begin().await.map_err(internal_error)?;
    sqlx::query(sql("DELETE FROM ssh_keys WHERE user_id = $1")).bind(&user_id).execute(&mut *transaction).await.map_err(internal_error)?;
    sqlx::query(sql("INSERT INTO ssh_keys (user_id, public_key, fingerprint, private_key_sealed) VALUES ($1, $2, $3, $4)"))
        .bind(&user_id)
        .bind(&key.public_key)
        .bind(&key.fingerprint)
        .bind(&sealed)
        .execute(&mut *transaction)
        .await
        .map_err(internal_error)?;
    let (created_at,) = sqlx::query_as::<_, (String,)>(sql("SELECT created_at FROM ssh_keys WHERE user_id = $1"))
        .bind(&user_id)
        .fetch_one(&mut *transaction)
        .await
        .map_err(internal_error)?;
    transaction.commit().await.map_err(internal_error)?;
    Ok(Json(SshKeyView { public_key: key.public_key, fingerprint: key.fingerprint, created_at }))
}

pub async fn delete_key(State(state): State<AppState>, SignedInUser(user_id): SignedInUser) -> Result<StatusCode, ApiError> {
    debug_assert!(!requires_ssh_enabled(KeyAction::Delete));
    let deleted = sqlx::query(sql("DELETE FROM ssh_keys WHERE user_id = $1")).bind(&user_id).execute(&state.db).await.map_err(internal_error)?;
    if deleted.rows_affected() == 0 {
        return Err((StatusCode::NOT_FOUND, "You have no SSH key".to_string()));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_ed25519_keys() {
        let key = generate("typstdrive-alice@drive.example").unwrap();
        assert!(key.public_key.starts_with("ssh-ed25519 "));
        assert!(key.public_key.ends_with(" typstdrive-alice@drive.example"));
        assert!(key.fingerprint.starts_with("SHA256:"));
        assert!(key.private_key.starts_with("-----BEGIN OPENSSH PRIVATE KEY-----"));
        assert!(key.private_key.ends_with('\n'));
        let parsed = PrivateKey::from_openssh(&key.private_key).unwrap();
        assert_eq!(parsed.public_key().fingerprint(HashAlg::Sha256).to_string(), key.fingerprint);
        assert_ne!(generate("x").unwrap().private_key, key.private_key);
    }

    #[test]
    fn keeps_key_comments_on_one_word() {
        assert_eq!(comment_text("alice.b_c-1", Some("drive.example")), "typstdrive-alice.b_c-1@drive.example");
        assert_eq!(comment_text("eve\nssh-ed25519 AAAA x@y", None), "typstdrive-evessh-ed25519AAAAxy");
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

    #[test]
    fn only_creating_keys_needs_ssh_enabled() {
        assert!(requires_ssh_enabled(KeyAction::Create));
        assert!(!requires_ssh_enabled(KeyAction::View));
        assert!(!requires_ssh_enabled(KeyAction::Delete));
    }
}
