use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::inputs::Drafts;
use crate::compile::compiler::{ClickTarget, DocumentStats, PagePoint};
use crate::compile::handlers::Diagnostic;
use crate::compile::page_marks::{MarkPosition, MarkRequest};
use crate::compile::page_text::{ClickSearch, SelectionBox};
use crate::compile::positions::Caret;
use crate::compile::speaker_notes::Note;

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ClientMessage {
    Known { hashes: Vec<String> },
    Viewport { pages: Vec<usize> },
    Drafts { files: Option<Drafts> },
    Refresh,
    Jump { seq: u64, path: Option<String>, offset: usize },
    Cursor { path: Option<String>, offset: Option<usize>, anchor: Option<usize>, edited: bool },
    Marks { marks: Vec<MarkRequest> },
    Click { seq: u64, page: usize, x: f64, y: f64, search: Option<ClickSearch> },
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ServerMessage<'a> {
    Update {
        version: u64,
        entrypoint: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        hashes: Option<Vec<&'a str>>,
        pages: HashMap<&'a str, &'a str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        stats: Option<&'a DocumentStats>,
        #[serde(skip_serializing_if = "Option::is_none")]
        notes: Option<&'a Vec<Option<Note>>>,
        errors: &'a [Diagnostic],
        caret: Option<Caret>,
        selection: Vec<SelectionBox>,
    },
    More {
        version: u64,
        pages: HashMap<&'a str, &'a str>,
    },
    Jump {
        seq: u64,
        positions: Vec<PagePoint>,
    },
    Caret {
        caret: Option<Caret>,
        selection: Vec<SelectionBox>,
    },
    Marks {
        marks: Vec<MarkPosition>,
    },
    Click {
        seq: u64,
        target: Option<ClickTarget>,
    },
}

impl ServerMessage<'_> {
    pub fn to_text(&self) -> Option<String> {
        serde_json::to_string(self).ok()
    }
}
