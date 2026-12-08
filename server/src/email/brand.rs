use super::appearance::{self, EmailAppearance, EmailMode};
use super::palette::{EmailPalettes, DEFAULT_THEME};
use crate::AppState;

pub struct EmailBrand {
    pub site_name: String,
    pub logo_url: Option<String>,
    pub palettes: EmailPalettes,
    pub mode: EmailMode,
}

fn is_hex_color(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#') && value[1..].chars().all(|character| character.is_ascii_hexdigit())
}

pub async fn load(state: &AppState) -> EmailBrand {
    let appearance = appearance::load(state).await;
    load_with(state, &appearance).await
}

pub async fn load_with(state: &AppState, appearance: &EmailAppearance) -> EmailBrand {
    let settings = crate::admin::branding::load(state).await;
    let theme_palettes = match appearance::palettes_for(state, &appearance.theme).await {
        Some(palettes) => palettes,
        None => EmailPalettes::builtin(DEFAULT_THEME).expect("the default email theme is built in"),
    };
    let palettes = if is_hex_color(&settings.accent_color) {
        theme_palettes.with_accent(&settings.accent_color)
    } else {
        theme_palettes
    };
    let logo_url = match crate::admin::branding::logo_updated_at(state).await {
        Some(updated_at) => crate::http::site_url::link(&format!("/api/branding/logo?v={}", updated_at.replace(' ', "T"))),
        None => None,
    };
    EmailBrand { site_name: settings.site_name, logo_url, palettes, mode: appearance.mode }
}
