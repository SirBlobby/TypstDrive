use std::collections::BTreeMap;

use super::cache::CachedFont;
use super::COMPILE_FOLDER;

const REGULAR_WEIGHT: i64 = 400;
const BOLD_WEIGHT: i64 = 700;
const LOWEST_BOLD_WEIGHT: i64 = 600;
const UNSAFE_NAME_CHARACTERS: [char; 8] = ['{', '}', '\\', '%', '#', '$', '/', ','];

const SERIES_BY_WEIGHT: [(i64, &str); 7] = [(100, "ul"), (200, "el"), (300, "l"), (500, "mb"), (600, "sb"), (800, "eb"), (900, "ub")];

fn closest<'a>(fonts: &[&'a CachedFont], italic: bool, target: i64, lowest: i64) -> Option<&'a CachedFont> {
    fonts
        .iter()
        .filter(|font| font.is_italic() == italic && font.weight >= lowest)
        .min_by_key(|font| (font.weight - target).abs())
        .copied()
}

fn family_fontspec(family: &str, fonts: &[&CachedFont]) -> Option<String> {
    let upright = closest(fonts, false, REGULAR_WEIGHT, 0).or_else(|| closest(fonts, true, REGULAR_WEIGHT, 0))?;
    let mut features = vec![format!("Path = {COMPILE_FOLDER}"), format!("UprightFont = {}", upright.compile_file_name())];

    let bold = closest(fonts, false, BOLD_WEIGHT, LOWEST_BOLD_WEIGHT);
    let italic = closest(fonts, true, REGULAR_WEIGHT, 0).filter(|font| font.weight < LOWEST_BOLD_WEIGHT);
    let bold_italic = closest(fonts, true, BOLD_WEIGHT, LOWEST_BOLD_WEIGHT);
    if let Some(font) = bold {
        features.push(format!("BoldFont = {}", font.compile_file_name()));
    }
    if let Some(font) = italic {
        features.push(format!("ItalicFont = {}", font.compile_file_name()));
    }
    if let Some(font) = bold_italic {
        features.push(format!("BoldItalicFont = {}", font.compile_file_name()));
    }

    for (weight, series) in SERIES_BY_WEIGHT {
        for (italic, shape) in [(false, "n"), (true, "it")] {
            if let Some(font) = fonts.iter().find(|font| font.weight == weight && font.is_italic() == italic) {
                features.push(format!("FontFace = {{{series}}}{{{shape}}}{{Font = {}}}", font.compile_file_name()));
            }
        }
    }

    let body = features.join(",\n  ");
    Some(format!("\\defaultfontfeatures[{family}]{{\n  {body}\n}}\n"))
}

fn fontspec_names(family: &str) -> Vec<String> {
    let without_spaces: String = family.chars().filter(|character| !character.is_whitespace()).collect();
    let mut names = vec![format!("{family}.fontspec")];
    if without_spaces != family {
        names.push(format!("{without_spaces}.fontspec"));
    }
    names
}

pub fn fontspec_files(fonts: &[CachedFont]) -> Vec<(String, String)> {
    let mut by_family: BTreeMap<&str, Vec<&CachedFont>> = BTreeMap::new();
    for font in fonts {
        by_family.entry(font.family.as_str()).or_default().push(font);
    }
    let mut files = Vec::new();
    for (family, family_fonts) in by_family {
        if family.trim().is_empty() || family.contains(UNSAFE_NAME_CHARACTERS) {
            continue;
        }
        let Some(contents) = family_fontspec(family, &family_fonts) else { continue };
        for name in fontspec_names(family) {
            files.push((name, contents.clone()));
        }
    }
    files
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::fontspec_files;
    use crate::fonts::cache::CachedFont;

    fn font(id: &str, family: &str, weight: i64, style: &str) -> CachedFont {
        CachedFont {
            file_id: id.to_string(),
            family: family.to_string(),
            file_name: format!("{id}.ttf"),
            weight,
            style: style.to_string(),
            data: Arc::new(Vec::new()),
        }
    }

    #[test]
    fn maps_regular_bold_italic_and_extra_weights() {
        let fonts = vec![
            font("regular", "Open Sans", 400, "normal"),
            font("bold", "Open Sans", 700, "normal"),
            font("italic", "Open Sans", 400, "italic"),
            font("bolditalic", "Open Sans", 700, "italic"),
            font("semibold", "Open Sans", 600, "normal"),
        ];
        let files = fontspec_files(&fonts);
        let names: Vec<&str> = files.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, vec!["Open Sans.fontspec", "OpenSans.fontspec"]);
        let (_, contents) = &files[0];
        assert!(contents.starts_with("\\defaultfontfeatures[Open Sans]{"));
        assert!(contents.contains("Path = typserif-fonts/"));
        assert!(contents.contains("UprightFont = regular.ttf"));
        assert!(contents.contains("BoldFont = bold.ttf"));
        assert!(contents.contains("ItalicFont = italic.ttf"));
        assert!(contents.contains("BoldItalicFont = bolditalic.ttf"));
        assert!(contents.contains("FontFace = {sb}{n}{Font = semibold.ttf}"));
    }

    #[test]
    fn a_single_light_font_is_still_usable() {
        let files = fontspec_files(&[font("light", "Thin Sans", 300, "normal")]);
        assert!(files[0].1.contains("UprightFont = light.ttf"));
        assert!(!files[0].1.contains("BoldFont"));
    }

    #[test]
    fn skips_names_that_would_break_latex() {
        assert!(fontspec_files(&[font("x", "Bad}Name", 400, "normal")]).is_empty());
    }
}
