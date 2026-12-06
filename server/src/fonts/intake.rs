use serde::Serialize;
use typst::foundations::Bytes;
use typst::text::{Font, FontStyle};

use super::library::NewFont;
use super::{is_font_name, ApiError};
use crate::drive::projects::zip_import::archive;
use crate::drive::projects::zip_import::policy::ZipImportPolicy;

const WEB_FONT_EXTENSIONS: [&str; 2] = [".woff", ".woff2"];

#[derive(Serialize)]
pub struct SkippedFile {
    pub name: String,
    pub reason: String,
}

#[derive(Default)]
pub struct Intake {
    pub fonts: Vec<NewFont>,
    pub skipped: Vec<SkippedFile>,
}

impl Intake {
    fn skip(&mut self, name: &str, reason: &str) {
        self.skipped.push(SkippedFile { name: name.to_string(), reason: reason.to_string() });
    }

    pub fn add_upload(&mut self, name: &str, data: Vec<u8>, policy: &ZipImportPolicy) -> Result<(), ApiError> {
        if name.to_lowercase().ends_with(".zip") {
            for file in archive::unpack(data, policy)? {
                self.add_file(&file.path, file.data);
            }
            return Ok(());
        }
        self.add_file(name, data);
        Ok(())
    }

    pub fn add_file(&mut self, path: &str, data: Vec<u8>) {
        let file_name = path.rsplit('/').next().unwrap_or(path);
        let lower = file_name.to_lowercase();
        if WEB_FONT_EXTENSIONS.iter().any(|extension| lower.ends_with(extension)) {
            self.skip(file_name, "Web fonts (WOFF, WOFF2) cannot be used by Typst or LaTeX. Use the TTF or OTF version.");
            return;
        }
        if !is_font_name(file_name) {
            return;
        }
        match read_font(file_name, data) {
            Some(font) => self.fonts.push(font),
            None => self.skip(file_name, "This is not a valid font file."),
        }
    }
}

fn style_name(style: FontStyle) -> &'static str {
    match style {
        FontStyle::Normal => "normal",
        FontStyle::Italic => "italic",
        FontStyle::Oblique => "oblique",
    }
}

pub fn read_font(file_name: &str, data: Vec<u8>) -> Option<NewFont> {
    if !crate::compile::fonts::is_font_data(&data) {
        return None;
    }
    let font = Font::iter(Bytes::new(data.clone())).next()?;
    let info = font.info();
    let family = info.family.trim().to_string();
    if family.is_empty() {
        return None;
    }
    Some(NewFont {
        family,
        file_name: file_name.to_string(),
        weight: i64::from(info.variant.weight.to_number()),
        style: style_name(info.variant.style).to_string(),
        stretch: (info.variant.stretch.to_ratio().get() * 1000.0).round() as i64,
        data,
    })
}

#[cfg(test)]
mod tests {
    use super::Intake;
    use crate::drive::projects::zip_import::policy::ZipImportPolicy;

    #[test]
    fn skips_web_fonts_with_a_reason_and_ignores_other_files() {
        let mut intake = Intake::default();
        intake.add_file("Roboto/Roboto-Regular.woff2", vec![0; 8]);
        intake.add_file("Roboto/OFL.txt", b"license".to_vec());
        assert!(intake.fonts.is_empty());
        assert_eq!(intake.skipped.len(), 1);
        assert_eq!(intake.skipped[0].name, "Roboto-Regular.woff2");
    }

    #[test]
    fn reports_files_that_only_look_like_fonts() {
        let mut intake = Intake::default();
        intake.add_file("fake.ttf", b"not a font".to_vec());
        assert!(intake.fonts.is_empty());
        assert_eq!(intake.skipped[0].reason, "This is not a valid font file.");
    }

    #[test]
    fn rejects_broken_zip_files() {
        let mut intake = Intake::default();
        let policy = ZipImportPolicy::default();
        assert!(intake.add_upload("fonts.zip", b"not a zip".to_vec(), &policy).is_err());
    }
}
