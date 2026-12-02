use serde::{Deserialize, Serialize};

use super::palette::{EmailPalette, EmailPalettes, DEFAULT_THEME};
use crate::admin::site_settings::{load_settings, save_settings};
use crate::AppState;

const THEME_KEY: &str = "email.theme";
const MODE_KEY: &str = "email.mode";
const SITE_THEME_PREFIX: &str = "site:";

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EmailMode {
    Auto,
    Light,
    Dark,
}

impl EmailMode {
    fn parse(value: &str) -> Self {
        match value {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::Auto,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub fn color_scheme(self) -> &'static str {
        match self {
            Self::Auto => "light dark",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct EmailAppearance {
    pub theme: String,
    pub mode: EmailMode,
}

pub async fn palettes_for(state: &AppState, theme: &str) -> Option<EmailPalettes> {
    let Some(theme_id) = theme.strip_prefix(SITE_THEME_PREFIX) else {
        return EmailPalettes::builtin(theme);
    };
    let cache = state.themes.read().await;
    let site_theme = cache.site.iter().find(|site_theme| site_theme.id == theme_id)?;
    Some(EmailPalettes {
        light: EmailPalette::from_theme(&site_theme.modes.light),
        dark: EmailPalette::from_theme(&site_theme.modes.dark),
    })
}

pub async fn load(state: &AppState) -> EmailAppearance {
    let settings = load_settings(state, "email.").await;
    let mode = EmailMode::parse(settings.get(MODE_KEY).map(String::as_str).unwrap_or_default());
    let theme = settings.get(THEME_KEY).cloned().unwrap_or_else(|| DEFAULT_THEME.to_string());
    let theme = if palettes_for(state, &theme).await.is_some() { theme } else { DEFAULT_THEME.to_string() };
    EmailAppearance { theme, mode }
}

pub async fn save(state: &AppState, appearance: &EmailAppearance) -> Result<(), sqlx::Error> {
    save_settings(state, &[(THEME_KEY, appearance.theme.clone()), (MODE_KEY, appearance.mode.as_str().to_string())]).await
}
