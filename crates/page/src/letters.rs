//! The letters that a page shows, and where.

use std::ops::Range;

use barre_mime::{MOST_PAGE_LETTERS, PageLetter, PageLine};
use blitz_dom::{BaseDocument, Node};
use parley::PositionedLayoutItem;
use parley::layout::BreakReason;

use crate::shown::has_text;

/// Such a color cannot be told from none.
const FAINT: f32 = 0.05;

/// A letter, or several that are drawn as one. All sizes are in the units of the page.
pub struct Seen<'a> {
    pub text: &'a str,
    /// Its place in the text of its box.
    pub range: Range<usize>,
    pub left: f32,
    pub right: f32,
    pub baseline: f32,
    pub size: f32,
    line: usize,
    top: f32,
    height: f32,
    goes_on: bool,
}

/// Text lies in the box around it, not in the element that it belongs to.
pub fn read_box(document: &BaseDocument, node: &Node, mut each: impl FnMut(Seen<'_>)) {
    let inline = node.element_data();
    let Some(inline) = inline.and_then(|element| element.inline_layout_data.as_ref()) else {
        return;
    };
    let Some(place) = document.get_client_bounding_rect(node.id) else {
        return;
    };
    let edge = node.final_layout();
    let left = place.x as f32 + edge.padding.left + edge.border.left;
    let top = place.y as f32 + edge.padding.top + edge.border.top + inline.block_offset;
    let scale = inline.layout.scale();
    for (number, line) in inline.layout.lines().enumerate() {
        let sizes = line.metrics();
        let goes_on = matches!(
            line.break_reason(),
            BreakReason::Regular | BreakReason::Emergency
        );
        let mut read = (usize::MAX, 0);
        for item in line.items() {
            let PositionedLayoutItem::GlyphRun(part) = item else {
                continue;
            };
            let run = part.run();
            if read.0 != run.index() {
                read = (run.index(), 0);
            }
            let is_seen = is_seen(document, part.style().brush.id);
            let mut x = part.offset();
            let clusters = run.visual_clusters().skip(read.1);
            for cluster in clusters.take_while(|one| one.style_index() == part.style_index()) {
                read.1 += 1;
                let start = x;
                x += cluster.advance();
                let range = cluster.text_range();
                let Some(text) = inline.text.get(range.clone()).filter(|_| is_seen) else {
                    continue;
                };
                each(Seen {
                    text,
                    range,
                    left: left + start.min(x) / scale,
                    right: left + start.max(x) / scale,
                    baseline: top + part.baseline() / scale,
                    size: run.font_size() / scale,
                    line: number,
                    top: top + sizes.block_min_coord / scale,
                    height: (sizes.block_max_coord - sizes.block_min_coord) / scale,
                    goes_on,
                });
            }
        }
    }
}

fn is_seen(document: &BaseDocument, id: blitz_dom::NodeId) -> bool {
    let style = document.get_node(id).and_then(|node| node.primary_styles());
    style.is_some_and(|style| style.get_inherited_text().color.alpha >= FAINT)
        && has_text(document, id)
}

/// A letter with its place in the text of its box.
type Piece = (usize, String, PageLetter);

/// The lines of a page in the order of the mail, which is the order for reading.
pub fn lines(document: &BaseDocument, width: f32, height: f32) -> Vec<PageLine> {
    let mut lines = Vec::new();
    let mut left = MOST_PAGE_LETTERS;
    document.visit(|_, node| {
        // One list of letters for each line of the box.
        let mut read: Vec<(usize, PageLine, Vec<Piece>)> = Vec::new();
        read_box(document, node, |seen| {
            let on_page = seen.right >= 0.0
                && seen.left <= width
                && seen.top + seen.height >= 0.0
                && seen.top <= height;
            let Ok(bytes) = u16::try_from(seen.text.len()) else {
                return;
            };
            if left == 0 || !on_page || seen.text.contains('\n') {
                return;
            }
            left -= 1;
            if read.last().is_none_or(|(number, ..)| *number != seen.line) {
                let line = PageLine {
                    text: String::new(),
                    top: seen.top,
                    height: seen.height,
                    letters: Vec::new(),
                    goes_on: seen.goes_on,
                };
                read.push((seen.line, line, Vec::new()));
            }
            let letter = PageLetter {
                bytes,
                left: seen.left,
                right: seen.right,
            };
            if let Some((.., letters)) = read.last_mut() {
                letters.push((seen.range.start, seen.text.to_owned(), letter));
            }
        });
        for (_, mut line, mut letters) in read {
            letters.sort_by_key(|(start, ..)| *start);
            for (_, text, letter) in letters {
                line.text.push_str(&text);
                line.letters.push(letter);
            }
            if !line.text.trim().is_empty() {
                lines.push(line);
            }
        }
    });
    lines
}
