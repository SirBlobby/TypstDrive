use serde::{Deserialize, Serialize};
use typst::layout::{Abs, Frame, FrameItem, Point, Transform};
use typst::syntax::{Source, Span};
use typst::text::TextItem;
use typst_layout::PagedDocument;

use crate::compile::world::MemoryWorld;

const BOX_ASCENT: f64 = 0.85;
const BOX_DESCENT: f64 = 0.25;
const MAX_SELECTION_BOXES: usize = 5000;
const VERTICAL_WEIGHT: f64 = 40.0;
const OTHER_LINE_DISTANCE: f64 = 0.6;
const EDGE_INSET_PT: f64 = 0.01;

#[derive(Serialize)]
pub struct SelectionBox {
    pub page: usize,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClickSearch {
    Nearest,
    Above,
    Below,
}

fn visit_text<F>(frame: &Frame, transform: Transform, visit: &mut F)
where
    F: FnMut(&TextItem, Point, Transform),
{
    for &(position, ref item) in frame.items() {
        match item {
            FrameItem::Group(group) => {
                let inner = transform.pre_concat(Transform::translate(position.x, position.y)).pre_concat(group.transform);
                visit_text(&group.frame, inner, visit);
            }
            FrameItem::Text(text) => visit(text, position, transform),
            _ => {}
        }
    }
}

struct NodeStarts<'a> {
    source: &'a Source,
    last: Option<(Span, Option<usize>)>,
}

impl NodeStarts<'_> {
    fn start_of(&mut self, span: Span) -> Option<usize> {
        if let Some((known, start)) = self.last {
            if known == span {
                return start;
            }
        }
        let start = if span.id() == Some(self.source.id()) { self.source.find(span).map(|node| node.offset()) } else { None };
        self.last = Some((span, start));
        start
    }
}

pub fn selection_boxes(world: &MemoryWorld, document: &PagedDocument, path: &str, utf16_from: usize, utf16_to: usize) -> Vec<SelectionBox> {
    boxes_in_ranges(world, document, path, &[(utf16_from, utf16_to)]).pop().unwrap_or_default()
}

pub fn boxes_in_ranges(world: &MemoryWorld, document: &PagedDocument, path: &str, utf16_ranges: &[(usize, usize)]) -> Vec<Vec<SelectionBox>> {
    let mut boxes: Vec<Vec<SelectionBox>> = utf16_ranges.iter().map(|_| Vec::new()).collect();
    let Some(source) = world.project_source(path) else {
        return boxes;
    };
    let lines = source.lines();
    let ranges: Vec<(usize, usize, usize)> = utf16_ranges
        .iter()
        .enumerate()
        .filter_map(|(index, &(from, to))| Some((index, lines.utf16_to_byte(from)?, lines.utf16_to_byte(to)?)))
        .filter(|(_, from, to)| from < to)
        .collect();
    if ranges.is_empty() {
        return boxes;
    }
    let mut starts = NodeStarts { source: &source, last: None };
    let mut box_count = 0;
    for (page_index, page) in document.pages().iter().enumerate() {
        let size = page.frame.size();
        if size.x <= Abs::zero() || size.y <= Abs::zero() {
            continue;
        }
        visit_text(&page.frame, Transform::identity(), &mut |text, position, transform| {
            let glyphs = placed_glyphs(text, position.x, &mut starts);
            for &(range_index, from, to) in &ranges {
                if box_count >= MAX_SELECTION_BOXES {
                    return;
                }
                let mut selected = glyphs.iter().filter(|glyph| glyph.start < to && glyph.end > from);
                let Some(first_glyph) = selected.next() else {
                    continue;
                };
                let right = selected.next_back().unwrap_or(first_glyph).right;
                let first = Point::new(first_glyph.left, position.y - text.size * BOX_ASCENT).transform(transform);
                let second = Point::new(right, position.y + text.size * BOX_DESCENT).transform(transform);
                box_count += 1;
                boxes[range_index].push(SelectionBox {
                    page: page_index + 1,
                    x: first.x.min(second.x) / size.x,
                    y: first.y.min(second.y) / size.y,
                    width: (second.x - first.x).abs() / size.x,
                    height: (second.y - first.y).abs() / size.y,
                });
            }
        });
    }
    boxes
}

struct PlacedGlyph {
    start: usize,
    end: usize,
    left: Abs,
    right: Abs,
}

fn placed_glyphs(text: &TextItem, text_start: Abs, starts: &mut NodeStarts) -> Vec<PlacedGlyph> {
    let mut placed = Vec::with_capacity(text.glyphs.len());
    let mut left = text_start;
    for glyph in &text.glyphs {
        let right = left + glyph.x_advance.at(text.size);
        if let Some(node_start) = starts.start_of(glyph.span.0) {
            let start = node_start + usize::from(glyph.span.1);
            placed.push(PlacedGlyph { start, end: start + glyph.range().len().max(1), left, right });
        }
        left = right;
    }
    placed
}

fn distance_outside(value: f64, low: f64, high: f64) -> f64 {
    (low - value).max(value - high).max(0.0)
}

pub fn nearest_text_point(frame: &Frame, click: Point, search: ClickSearch) -> Option<Point> {
    let (click_x, click_y) = (click.x.to_pt(), click.y.to_pt());
    let mut best: Option<(f64, Point)> = None;
    visit_text(frame, Transform::identity(), &mut |text, position, transform| {
        if !text.glyphs.iter().any(|glyph| glyph.span.0.id().is_some()) {
            return;
        }
        let start = position.transform(transform);
        let end = Point::new(position.x + text.width(), position.y).transform(transform);
        let (left, right) = (start.x.min(end.x).to_pt(), start.x.max(end.x).to_pt());
        let font_size = text.size.to_pt();
        let baseline = start.y.to_pt();
        let middle = baseline - font_size * 0.5;
        let on_wanted_side = match search {
            ClickSearch::Nearest => true,
            ClickSearch::Above => middle < click_y - font_size * OTHER_LINE_DISTANCE,
            ClickSearch::Below => middle > click_y + font_size * OTHER_LINE_DISTANCE,
        };
        if !on_wanted_side || right - left <= EDGE_INSET_PT * 2.0 {
            return;
        }
        let vertical = distance_outside(click_y, baseline - font_size, baseline);
        let horizontal = distance_outside(click_x, left, right);
        let cost = vertical * VERTICAL_WEIGHT + horizontal;
        if best.as_ref().is_none_or(|(lowest, _)| cost < *lowest) {
            let x = click_x.clamp(left + EDGE_INSET_PT, right - EDGE_INSET_PT);
            best = Some((cost, Point::new(Abs::pt(x), Abs::pt(middle))));
        }
    });
    best.map(|(_, point)| point)
}
