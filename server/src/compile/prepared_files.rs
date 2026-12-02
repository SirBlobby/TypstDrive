use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use typst::foundations::Bytes;
use typst::syntax::{FileId, Source};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;

use crate::compile::fonts::shared_fonts;

pub type SourceCache = Arc<Mutex<HashMap<FileId, Source>>>;

#[derive(Clone)]
pub struct PreparedFiles {
    pub files: HashMap<String, Bytes>,
    pub local_packages: HashMap<String, HashMap<String, Bytes>>,
    pub custom_book: Option<LazyHash<FontBook>>,
    pub fonts: Vec<Font>,
    pub font_file_names: Vec<String>,
}

fn is_font_file(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.ends_with(".ttf") || lower.ends_with(".otf")
}

fn custom_book(custom_fonts: Vec<typst::text::FontInfo>) -> Option<LazyHash<FontBook>> {
    if custom_fonts.is_empty() {
        return None;
    }
    let mut book = shared_fonts().book();
    for info in custom_fonts {
        book.push(info);
    }
    Some(LazyHash::new(book))
}

impl PreparedFiles {
    pub fn new(files: HashMap<String, Vec<u8>>, local_packages: HashMap<String, HashMap<String, Vec<u8>>>) -> Self {
        let files: HashMap<String, Bytes> = files.into_iter().map(|(name, data)| (name, Bytes::new(data))).collect();
        let local_packages = local_packages
            .into_iter()
            .map(|(key, package_files)| (key, package_files.into_iter().map(|(path, data)| (path, Bytes::new(data))).collect()))
            .collect();

        let mut font_names: Vec<&String> = files.keys().filter(|name| is_font_file(name)).collect();
        font_names.sort();
        let mut custom_fonts = Vec::new();
        let mut fonts = Vec::new();
        let mut font_file_names = Vec::new();
        for name in font_names {
            for font in Font::iter(files[name].clone()) {
                custom_fonts.push(font.info().clone());
                fonts.push(font);
                font_file_names.push(name.clone());
            }
        }

        Self { files, local_packages, custom_book: custom_book(custom_fonts), fonts, font_file_names }
    }

    pub fn with_texts(&self, texts: HashMap<String, String>) -> Self {
        let mut prepared = self.clone();
        for (path, text) in texts {
            prepared.files.insert(path, Bytes::new(text.into_bytes()));
        }
        prepared
    }
}
