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
    let Some(source) = world.project_source(path) else {
        return Vec::new();
    };
    let (Some(from), Some(to)) = (source.lines().utf16_to_byte(utf16_from), source.lines().utf16_to_byte(utf16_to)) else {
        return Vec::new();
    };
    let mut starts = NodeStarts { source: &source, last: None };
    let mut boxes = Vec::new();
    for (index, page) in document.pages().iter().enumerate() {
        let size = page.frame.size();
        if size.x <= Abs::zero() || size.y <= Abs::zero() {
            continue;
        }
        visit_text(&page.frame, Transform::identity(), &mut |text, position, transform| {
            if boxes.len() >= MAX_SELECTION_BOXES {
                return;
            }
            let mut selected: Option<(Abs, Abs)> = None;
            let mut x = position.x;
            for glyph in &text.glyphs {
                let next_x = x + glyph.x_advance.at(text.size);
                if let Some(node_start) = starts.start_of(glyph.span.0) {
                    let start = node_start + usize::from(glyph.span.1);
                    let end = start + glyph.range().len().max(1);
                    if start < to && end > from {
                        let left = selected.map_or(x, |(left, _)| left);
                        selected = Some((left, next_x));
                    }
                }
                x = next_x;
            }
            let Some((left, right)) = selected else {
                return;
            };
            let first = Point::new(left, position.y - text.size * BOX_ASCENT).transform(transform);
            let second = Point::new(right, position.y + text.size * BOX_DESCENT).transform(transform);
            boxes.push(SelectionBox {
                page: index + 1,
                x: first.x.min(second.x) / size.x,
                y: first.y.min(second.y) / size.y,
                width: (second.x - first.x).abs() / size.x,
                height: (second.y - first.y).abs() / size.y,
            });
        });
    }
    boxes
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
