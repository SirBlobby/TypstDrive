use crate::db::sql;
use crate::security::sealed_secrets;
use crate::AppState;

const LEGACY_SEALED_NAME: &str = "totp_secret";

fn sealed_name(user_id: &str) -> String {
    format!("totp_secret:{user_id}")
}

pub fn seal_secret(state: &AppState, user_id: &str, secret: &str) -> String {
    sealed_secrets::seal(&state.key, &sealed_name(user_id), secret)
}

pub fn open_secret(state: &AppState, user_id: &str, sealed: &str) -> Option<String> {
    sealed_secrets::open(&state.key, &sealed_name(user_id), sealed)
}

fn resealed(state: &AppState, user_id: &str, sealed: Option<String>) -> Option<String> {
    let sealed = sealed?;
    if open_secret(state, user_id, &sealed).is_some() {
        return Some(sealed);
    }
    sealed_secrets::open(&state.key, LEGACY_SEALED_NAME, &sealed).map(|secret| seal_secret(state, user_id, &secret))
}

pub async fn reseal_legacy_secrets(state: &AppState) {
    let rows = sqlx::query_as::<_, (String, Option<String>, Option<String>)>(sql(
        "SELECT id, totp_secret, totp_setup_secret FROM users WHERE totp_secret IS NOT NULL OR totp_setup_secret IS NOT NULL",
    ))
    .fetch_all(&state.db)
    .await;
    let rows = match rows {
        Ok(rows) => rows,
        Err(error) => {
            tracing::error!("Could not load authenticator secrets to reseal: {error}");
            return;
        }
    };
    for (user_id, secret, setup_secret) in rows {
        let new_secret = resealed(state, &user_id, secret.clone());
        let new_setup_secret = resealed(state, &user_id, setup_secret.clone());
        if new_secret == secret && new_setup_secret == setup_secret {
            continue;
        }
        let updated = sqlx::query(sql("UPDATE users SET totp_secret = $1, totp_setup_secret = $2 WHERE id = $3"))
            .bind(&new_secret)
            .bind(&new_setup_secret)
            .bind(&user_id)
            .execute(&state.db)
            .await;
        if let Err(error) = updated {
            tracing::error!("Could not reseal the authenticator secret of {user_id}: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binds_secrets_to_their_user() {
        let key = axum_extra::extract::cookie::Key::generate();
        let sealed = sealed_secrets::seal(&key, &sealed_name("alice"), "SECRET");
        assert_eq!(sealed_secrets::open(&key, &sealed_name("alice"), &sealed).as_deref(), Some("SECRET"));
        assert_eq!(sealed_secrets::open(&key, &sealed_name("mallory"), &sealed), None);
    }
}
