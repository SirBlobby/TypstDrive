use serde::Serialize;
use typst::introspection::PagedPosition;
use typst::layout::{Abs, Frame, FrameItem, Point, Transform};
use typst::syntax::{LinkedNode, Side, Source, Span, SyntaxKind};
use typst::World;
use typst_ide::Jump;
use typst_layout::PagedDocument;

use crate::compile::compiler::{ClickTarget, CompileFailure, PagePoint};
use crate::compile::page_text::{nearest_text_point, ClickSearch};
use crate::compile::world::{project_path, MemoryWorld};

const CARET_ASCENT: f64 = 0.8;
const NEW_LINE_DISTANCE: f64 = 1.6;
const MAX_LEAVES_BACK: usize = 200;
const EMPTY_PAGE_CARET_X: f64 = 0.119;
const EMPTY_PAGE_CARET_Y: f64 = 0.084;
const EMPTY_PAGE_CARET_PT: f64 = 11.0;

#[derive(Serialize)]
pub struct Caret {
    pub page: usize,
    pub x: f64,
    pub y: f64,
    pub height: f64,
}

struct CaretHit {
    end: usize,
    page: usize,
    point: Point,
    font_size: Abs,
}

fn is_text(node: &LinkedNode) -> bool {
    matches!(node.kind(), SyntaxKind::Text | SyntaxKind::MathText)
}

fn is_editable_markup(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::Text
            | SyntaxKind::MathText
            | SyntaxKind::SpaceNoNewline
            | SyntaxKind::SpaceWithNewline
            | SyntaxKind::SmartQuote
            | SyntaxKind::Escape
            | SyntaxKind::Shorthand
            | SyntaxKind::Linebreak
            | SyntaxKind::Parbreak
    )
}

fn is_in_markup(leaf: &LinkedNode) -> bool {
    let mut kind = leaf.kind();
    let mut ancestor = leaf.parent();
    while kind != SyntaxKind::Markup {
        let Some(parent) = ancestor else {
            return false;
        };
        kind = parent.kind();
        let is_formatting = matches!(
            kind,
            SyntaxKind::Markup
                | SyntaxKind::Strong
                | SyntaxKind::Emph
                | SyntaxKind::Heading
                | SyntaxKind::ListItem
                | SyntaxKind::EnumItem
                | SyntaxKind::TermItem
        );
        if !is_formatting {
            return false;
        }
        ancestor = parent.parent();
    }
    true
}

pub fn page_point(document: &PagedDocument, position: &PagedPosition) -> Option<PagePoint> {
    let size = document.pages().get(position.page.get() - 1)?.frame.size();
    if size.x <= Abs::zero() || size.y <= Abs::zero() {
        return None;
    }
    Some(PagePoint { page: position.page.get(), x: position.point.x / size.x, y: position.point.y / size.y })
}

fn source_at(world: &MemoryWorld, path: &str, utf16_offset: usize) -> Option<(Source, usize)> {
    let source = world.project_source(path)?;
    let cursor = source.lines().utf16_to_byte(utf16_offset)?;
    Some((source, cursor))
}

fn text_leaf_at(root: &LinkedNode, cursor: usize) -> Option<(Span, usize)> {
    let node = root
        .leaf_at(cursor, Side::Before)
        .filter(is_text)
        .or_else(|| root.leaf_at(cursor, Side::After).filter(is_text))?;
    Some((node.span(), cursor.saturating_sub(node.offset())))
}

pub fn with_utf16_ranges(world: &MemoryWorld, failure: CompileFailure) -> CompileFailure {
    failure
        .into_iter()
        .map(|(diagnostic, range)| {
            let source = diagnostic.span.id().and_then(|id| world.source(id).ok());
            let utf16_range = source.zip(range).and_then(|(source, range)| {
                let lines = source.lines();
                Some(lines.byte_to_utf16(range.start)?..lines.byte_to_utf16(range.end)?)
            });
            (diagnostic, utf16_range)
        })
        .collect()
}

pub fn cursor_positions(world: &MemoryWorld, document: &PagedDocument, path: &str, utf16_offset: usize) -> Vec<PagePoint> {
    let Some((source, cursor)) = source_at(world, path, utf16_offset) else {
        return Vec::new();
    };
    typst_ide::jump_from_cursor(document, &source, cursor)
        .iter()
        .filter_map(|position| page_point(document, position))
        .collect()
}

pub fn click_target(world: &MemoryWorld, document: &PagedDocument, page: usize, x: f64, y: f64) -> Option<ClickTarget> {
    let size = document.pages().get(page.checked_sub(1)?)?.frame.size();
    let position = PagedPosition {
        page: std::num::NonZeroUsize::new(page)?,
        point: Point::new(size.x * x.clamp(0.0, 1.0), size.y * y.clamp(0.0, 1.0)),
    };
    match typst_ide::jump_from_click(world, document, &position)? {
        Jump::File(id, byte) => {
            let path = project_path(id)?;
            let source = world.source(id).ok()?;
            let offset = source.lines().byte_to_utf16(byte)?;
            let editable = LinkedNode::new(source.root())
                .leaf_at(byte, Side::After)
                .is_some_and(|leaf| is_editable_markup(leaf.kind()));
            Some(ClickTarget::Source { path, offset, editable })
        }
        Jump::Position(target) => page_point(document, &target).map(ClickTarget::Page),
        Jump::Url(_) => None,
    }
}

pub fn click_target_near(world: &MemoryWorld, document: &PagedDocument, page: usize, x: f64, y: f64, search: ClickSearch) -> Option<ClickTarget> {
    if search == ClickSearch::Nearest {
        if let Some(target) = click_target(world, document, page, x, y) {
            return Some(target);
        }
    }
    let target_on = |page: usize, x: f64, y: f64| {
        let frame = &document.pages().get(page.checked_sub(1)?)?.frame;
        let size = frame.size();
        if size.x <= Abs::zero() || size.y <= Abs::zero() {
            return None;
        }
        let point = nearest_text_point(frame, Point::new(size.x * x, size.y * y), search)?;
        click_target(world, document, page, point.x / size.x, point.y / size.y)
    };
    target_on(page, x, y).or_else(|| match search {
        ClickSearch::Nearest => None,
        ClickSearch::Above => target_on(page.checked_sub(1)?, x, 2.0),
        ClickSearch::Below => target_on(page.checked_add(1)?, x, -1.0),
    })
}

pub fn caret(world: &MemoryWorld, document: &PagedDocument, path: &str, utf16_offset: usize) -> Option<Caret> {
    let (source, cursor) = source_at(world, path, utf16_offset)?;
    let root = LinkedNode::new(source.root());
    let hit = match text_leaf_at(&root, cursor).and_then(|(span, within)| caret_hit(document, span, within)) {
        Some(hit) => hit,
        None => {
            let sides = [Side::Before, Side::After];
            if !source.text().is_empty() && !sides.iter().any(|side| root.leaf_at(cursor, *side).is_some_and(|leaf| is_in_markup(&leaf))) {
                return None;
            }
            match caret_after_previous_text(document, &source, &root, cursor) {
                Some(hit) => hit,
                None => return empty_page_caret(document),
            }
        }
    };
    let size = document.pages().get(hit.page - 1)?.frame.size();
    if size.x <= Abs::zero() || size.y <= Abs::zero() {
        return None;
    }
    let top = hit.point.y - hit.font_size * CARET_ASCENT;
    Some(Caret { page: hit.page, x: hit.point.x / size.x, y: top / size.y, height: hit.font_size / size.y })
}

fn caret_hit(document: &PagedDocument, span: Span, within: usize) -> Option<CaretHit> {
    let mut best = None;
    for (index, page) in document.pages().iter().enumerate() {
        if find_caret(&page.frame, Transform::identity(), span, within, index + 1, &mut best) {
            break;
        }
    }
    best
}

fn caret_after_previous_text(document: &PagedDocument, source: &Source, root: &LinkedNode, cursor: usize) -> Option<CaretHit> {
    let mut leaf = root.leaf_at(cursor, Side::Before)?;
    for _ in 0..MAX_LEAVES_BACK {
        let range = leaf.range();
        if is_text(&leaf) && range.end <= cursor {
            if let Some(mut hit) = caret_hit(document, leaf.span(), range.len()) {
                let between = &source.text()[range.end..cursor];
                let line_breaks = between.matches('\n').count();
                let starts_new_line = line_breaks >= 2 || (line_breaks == 1 && !between.trim().is_empty());
                if starts_new_line {
                    if let Some(start) = caret_hit(document, leaf.span(), 0) {
                        hit.point.x = start.point.x;
                    }
                    hit.point.y += hit.font_size * NEW_LINE_DISTANCE;
                }
                return Some(hit);
            }
        }
        leaf = leaf.prev_leaf()?;
    }
    None
}

fn empty_page_caret(document: &PagedDocument) -> Option<Caret> {
    let height = document.pages().first()?.frame.size().y;
    if height <= Abs::zero() {
        return None;
    }
    Some(Caret { page: 1, x: EMPTY_PAGE_CARET_X, y: EMPTY_PAGE_CARET_Y, height: Abs::pt(EMPTY_PAGE_CARET_PT) / height })
}

fn find_caret(frame: &Frame, transform: Transform, span: Span, within: usize, page: usize, best: &mut Option<CaretHit>) -> bool {
    for &(position, ref item) in frame.items() {
        match item {
            FrameItem::Group(group) => {
                let inner = transform.pre_concat(Transform::translate(position.x, position.y)).pre_concat(group.transform);
                if find_caret(&group.frame, inner, span, within, page, best) {
                    return true;
                }
            }
            FrameItem::Text(text) => {
                let mut x = position.x;
                for glyph in &text.glyphs {
                    let advance = glyph.x_advance.at(text.size);
                    if glyph.span.0 == span {
                        let start = usize::from(glyph.span.1);
                        let end = start + glyph.range().len().max(1);
                        let found = if start <= within && within < end {
                            Some((x, end, true))
                        } else if within >= end && best.as_ref().is_none_or(|hit| end >= hit.end) {
                            Some((x + advance, end, false))
                        } else {
                            None
                        };
                        if let Some((caret_x, hit_end, exact)) = found {
                            let point = Point::new(caret_x, position.y).transform(transform);
                            *best = Some(CaretHit { end: hit_end, page, point, font_size: text.size });
                            if exact {
                                return true;
                            }
                        }
                    }
                    x += advance;
                }
            }
            _ => {}
        }
    }
    false
}
