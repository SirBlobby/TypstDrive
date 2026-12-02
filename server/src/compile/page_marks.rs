use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::compile::compiler::CompiledDocument;
use crate::compile::page_text::{boxes_in_ranges, SelectionBox};
use crate::compile::positions::{self, Caret};

pub const MAX_MARKS: usize = 300;
const MAX_MARK_CARETS: usize = 30;

#[derive(Clone, Deserialize)]
pub struct MarkRequest {
    id: String,
    path: Option<String>,
    from: usize,
    to: usize,
    caret: Option<usize>,
}

#[derive(Serialize)]
pub struct MarkPosition {
    id: String,
    caret: Option<Caret>,
    boxes: Vec<SelectionBox>,
}

pub fn mark_positions(compiled: &CompiledDocument, entrypoint: &str, requests: Vec<MarkRequest>) -> Vec<MarkPosition> {
    let mut by_path: HashMap<String, Vec<MarkRequest>> = HashMap::new();
    for request in requests {
        let path = request.path.clone().unwrap_or_else(|| entrypoint.to_string());
        by_path.entry(path).or_default().push(request);
    }
    let mut found = Vec::new();
    let mut carets_left = MAX_MARK_CARETS;
    for (path, requests) in by_path {
        let ranges: Vec<(usize, usize)> = requests.iter().map(|request| (request.from, request.to)).collect();
        let boxes = boxes_in_ranges(&compiled.world, &compiled.document, &path, &ranges);
        for (request, boxes) in requests.into_iter().zip(boxes) {
            let caret = request.caret.filter(|_| carets_left > 0).and_then(|offset| {
                carets_left -= 1;
                positions::caret(&compiled.world, &compiled.document, &path, offset)
            });
            found.push(MarkPosition { id: request.id, caret, boxes });
        }
    }
    found
}
