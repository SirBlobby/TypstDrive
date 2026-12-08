use std::sync::OnceLock;
use std::time::Duration;

use ldap3::{ldap_escape, LdapConnAsync, LdapConnSettings, Scope, SearchEntry};

use super::{env_flag, env_value, linking, ExternalProfile, ProviderConfig, ProviderKind};
use crate::accounts::auth_settings::AuthSettings;
use crate::AppState;

pub const LDAP_PROVIDER_ID: &str = "ldap";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const DEFAULT_FILTER: &str = "(|(uid={login})(mail={login}))";
const LOGIN_PLACEHOLDER: &str = "{login}";

pub struct LdapConfig {
    url: String,
    start_tls: bool,
    bind_dn: Option<String>,
    bind_password: Option<String>,
    base_dn: String,
    user_filter: String,
    id_attribute: String,
    email_attribute: String,
    username_attribute: String,
    name_attribute: String,
    trust_email: bool,
    provider: ProviderConfig,
}

fn load_config() -> Option<LdapConfig> {
    let url = env_value("LDAP_URL")?;
    let Some(base_dn) = env_value("LDAP_BASE_DN") else {
        tracing::warn!("LDAP: LDAP_URL is set but LDAP_BASE_DN is missing, so LDAP sign-in is off");
        return None;
    };
    let user_filter = env_value("LDAP_USER_FILTER").unwrap_or_else(|| DEFAULT_FILTER.to_string());
    if !user_filter.contains(LOGIN_PLACEHOLDER) {
        tracing::warn!("LDAP: LDAP_USER_FILTER must contain {LOGIN_PLACEHOLDER}, so LDAP sign-in is off");
        return None;
    }
    let name = env_value("LDAP_NAME").unwrap_or_else(|| "Directory".to_string());
    let trust_email = env_value("LDAP_TRUST_EMAIL").is_none_or(|value| !(value.eq_ignore_ascii_case("false") || value == "0"));
    Some(LdapConfig {
        url,
        start_tls: env_flag("LDAP_STARTTLS"),
        bind_dn: env_value("LDAP_BIND_DN"),
        bind_password: env_value("LDAP_BIND_PASSWORD"),
        base_dn,
        user_filter,
        id_attribute: env_value("LDAP_ID_ATTRIBUTE").unwrap_or_else(|| "entryUUID".to_string()),
        email_attribute: env_value("LDAP_EMAIL_ATTRIBUTE").unwrap_or_else(|| "mail".to_string()),
        username_attribute: env_value("LDAP_USERNAME_ATTRIBUTE").unwrap_or_else(|| "uid".to_string()),
        name_attribute: env_value("LDAP_NAME_ATTRIBUTE").unwrap_or_else(|| "cn".to_string()),
        trust_email,
        provider: ProviderConfig {
            id: LDAP_PROVIDER_ID.to_string(),
            name,
            kind: ProviderKind::Ldap,
            client_id: String::new(),
            client_secret: String::new(),
            scopes: String::new(),
            trust_email,
            hosted_domain: None,
            secret_in_body: false,
        },
    })
}

pub fn config() -> Option<&'static LdapConfig> {
    static CONFIG: OnceLock<Option<LdapConfig>> = OnceLock::new();
    CONFIG.get_or_init(load_config).as_ref()
}

pub fn directory_name() -> Option<&'static str> {
    config().map(|config| config.provider.name.as_str())
}

fn first_value(entry: &SearchEntry, attribute: &str) -> Option<String> {
    entry
        .attrs
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(attribute))
        .and_then(|(_, values)| values.first())
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

async fn find_and_verify(config: &LdapConfig, login: &str, password: &str) -> Result<Option<ExternalProfile>, String> {
    let settings = LdapConnSettings::new().set_conn_timeout(CONNECT_TIMEOUT).set_starttls(config.start_tls);
    let (connection, mut ldap) = LdapConnAsync::with_settings(settings, &config.url).await.map_err(|error| error.to_string())?;
    ldap3::drive!(connection);

    if let (Some(bind_dn), Some(bind_password)) = (&config.bind_dn, &config.bind_password) {
        ldap.simple_bind(bind_dn, bind_password)
            .await
            .and_then(|result| result.success())
            .map_err(|error| format!("the service account could not sign in: {error}"))?;
    }

    let filter = config.user_filter.replace(LOGIN_PLACEHOLDER, &ldap_escape(login));
    let attributes = vec![
        config.id_attribute.as_str(),
        config.email_attribute.as_str(),
        config.username_attribute.as_str(),
        config.name_attribute.as_str(),
    ];
    let (entries, _) = ldap
        .search(&config.base_dn, Scope::Subtree, &filter, attributes)
        .await
        .and_then(|result| result.success())
        .map_err(|error| format!("the search failed: {error}"))?;

    if entries.len() != 1 {
        let _ = ldap.unbind().await;
        return Ok(None);
    }
    let entry = SearchEntry::construct(entries.into_iter().next().expect("one entry"));

    let password_matches = ldap.simple_bind(&entry.dn, password).await.and_then(|result| result.success()).is_ok();
    let _ = ldap.unbind().await;
    if !password_matches {
        return Ok(None);
    }

    let email = first_value(&entry, &config.email_attribute).map(|email| email.to_lowercase());
    Ok(Some(ExternalProfile {
        subject: first_value(&entry, &config.id_attribute).unwrap_or_else(|| entry.dn.clone()),
        email_verified: email.is_some() && config.trust_email,
        email,
        can_match_existing_account: config.trust_email,
        preferred_username: first_value(&entry, &config.username_attribute),
        display_name: first_value(&entry, &config.name_attribute),
    }))
}

pub async fn sign_in(state: &AppState, settings: &AuthSettings, login: &str, password: &str) -> Result<Option<String>, String> {
    let Some(config) = config() else {
        return Ok(None);
    };
    if login.trim().is_empty() || password.is_empty() || !settings.provider_enabled(LDAP_PROVIDER_ID) {
        return Ok(None);
    }
    let profile = match find_and_verify(config, login.trim(), password).await {
        Ok(Some(profile)) => profile,
        Ok(None) => return Ok(None),
        Err(error) => {
            tracing::warn!("LDAP sign-in failed: {error}");
            return Ok(None);
        }
    };
    linking::resolve_account(state, &config.provider, &profile, settings).await.map(Some)
}
