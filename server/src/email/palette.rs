use crate::themes::palette::ThemePalette;

const MIN_WHITE_CONTRAST: f64 = 3.0;
const LIGHT_BUTTON_TEXT: &str = "#ffffff";
const DARK_BUTTON_TEXT: &str = "#111111";

pub const DEFAULT_THEME: &str = "Cerberus";

struct BuiltinTheme {
    name: &'static str,
    light: [&'static str; 7],
    dark: [&'static str; 7],
}

const BUILTIN_THEMES: &[BuiltinTheme] = &[
    BuiltinTheme {
        name: DEFAULT_THEME,
        light: ["#f8f8fa", "#ffffff", "#ececf0", "#e2e2e8", "#18181b", "#5f5f6b", "#4f46e5"],
        dark: ["#171717", "#121212", "#1f1f1f", "#262626", "#f5f5f5", "#737373", "#818cf8"],
    },
    BuiltinTheme {
        name: "Catppuccin",
        light: ["#e6e9ef", "#eff1f5", "#dce0e8", "#ccd0da", "#4c4f69", "#6c6f85", "#1e66f5"],
        dark: ["#1e1e2e", "#181825", "#45475a", "#313244", "#cdd6f4", "#6c7086", "#89b4fa"],
    },
    BuiltinTheme {
        name: "Arch Linux",
        light: ["#f5f7f9", "#ffffff", "#e8edf1", "#d5dde3", "#1f2328", "#59636e", "#0a6ea8"],
        dark: ["#0d1117", "#010409", "#161b22", "#21262d", "#c9d1d9", "#6e7681", "#1793d1"],
    },
    BuiltinTheme {
        name: "Sandstone",
        light: ["#f4efe6", "#fbf8f3", "#eae3d6", "#dfd0b8", "#222831", "#5c5f66", "#7a6a52"],
        dark: ["#222831", "#1b2027", "#2c323b", "#393e46", "#dfd0b8", "#948979", "#b09f84"],
    },
];

#[derive(Clone)]
pub struct EmailPalette {
    page: String,
    card: String,
    sunken: String,
    line: String,
    ink: String,
    ink_muted: String,
    accent: String,
}

#[derive(Clone)]
pub struct EmailPalettes {
    pub light: EmailPalette,
    pub dark: EmailPalette,
}

fn linear_channel(color: &str, start: usize) -> f64 {
    let value = color.get(start..start + 2).and_then(|digits| u8::from_str_radix(digits, 16).ok()).unwrap_or(0);
    let channel = f64::from(value) / 255.0;
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

fn button_text(accent: &str) -> &'static str {
    let luminance = 0.2126 * linear_channel(accent, 1) + 0.7152 * linear_channel(accent, 3) + 0.0722 * linear_channel(accent, 5);
    if 1.05 / (luminance + 0.05) >= MIN_WHITE_CONTRAST {
        LIGHT_BUTTON_TEXT
    } else {
        DARK_BUTTON_TEXT
    }
}

impl EmailPalette {
    fn from_colors([page, card, sunken, line, ink, ink_muted, accent]: [&str; 7]) -> Self {
        Self {
            page: page.to_string(),
            card: card.to_string(),
            sunken: sunken.to_string(),
            line: line.to_string(),
            ink: ink.to_string(),
            ink_muted: ink_muted.to_string(),
            accent: accent.to_string(),
        }
    }

    pub fn from_theme(theme: &ThemePalette) -> Self {
        Self::from_colors([
            &theme.surface_muted,
            &theme.surface,
            &theme.surface_sunken,
            &theme.line,
            &theme.ink,
            &theme.ink_muted,
            &theme.accent,
        ])
    }

    pub fn values(&self) -> Vec<(&'static str, String)> {
        vec![
            ("color_page", self.page.clone()),
            ("color_card", self.card.clone()),
            ("color_sunken", self.sunken.clone()),
            ("color_line", self.line.clone()),
            ("color_ink", self.ink.clone()),
            ("color_ink_muted", self.ink_muted.clone()),
            ("color_accent", self.accent.clone()),
            ("color_button_text", button_text(&self.accent).to_string()),
        ]
    }
}

impl EmailPalettes {
    pub fn builtin(name: &str) -> Option<Self> {
        let theme = BUILTIN_THEMES.iter().find(|theme| theme.name == name)?;
        Some(Self { light: EmailPalette::from_colors(theme.light), dark: EmailPalette::from_colors(theme.dark) })
    }

    pub fn with_accent(mut self, accent: &str) -> Self {
        self.light.accent = accent.to_string();
        self.dark.accent = accent.to_string();
        self
    }
}

#[cfg(test)]
mod tests {
    use super::{button_text, EmailPalettes, DEFAULT_THEME};

    #[test]
    fn button_text_stays_readable() {
        assert_eq!(button_text("#4f46e5"), "#ffffff");
        assert_eq!(button_text("#89b4fa"), "#111111");
        assert_eq!(button_text("#ffffff"), "#111111");
    }

    #[test]
    fn the_default_theme_exists() {
        assert!(EmailPalettes::builtin(DEFAULT_THEME).is_some());
        assert!(EmailPalettes::builtin("Unknown").is_none());
    }
}
