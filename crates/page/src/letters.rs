//! The letters that a page shows, and where.

use std::ops::Range;

use barre_mime::{Bitmap, MOST_PAGE_LETTERS, PageLetter, PageLine};
use blitz_dom::{BaseDocument, Node};
use parley::PositionedLayoutItem;
use parley::layout::BreakReason;

use crate::shown::{has_text, window};

/// Such a color cannot be told from none.
const FAINT: f32 = 0.05;
/// Letters that change no pixel by at least this much cannot be seen.
const LEAST_CONTRAST: u8 = 12;
/// Huge letters without a color would take long to look at.
const MOST_PIXELS: usize = 60_000_000;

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

/// Whether the letters changed something in this part of the picture. Lines under
/// them and patterns behind them are in `bare` as well.
fn is_drawn(
    picture: &Bitmap,
    bare: &Bitmap,
    [left, top, right, bottom]: [f32; 4],
    pixels_left: &mut usize,
) -> bool {
    // Clip both edges before converting a row offset to bytes. A box can lie
    // entirely outside the bitmap.
    let width = picture.width as usize;
    let height = picture.height as usize;
    let columns = (left as usize).min(width)..(right.ceil() as usize).min(width);
    let rows = (top as usize).min(height)..(bottom.ceil() as usize).min(height);
    if columns.is_empty() || rows.is_empty() {
        return false;
    }
    for row in rows {
        let Some(rest) = pixels_left.checked_sub(columns.len()) else {
            *pixels_left = 0;
            return false;
        };
        *pixels_left = rest;
        let start = row * width;
        let bytes = (start + columns.start) * 4..(start + columns.end) * 4;
        let with = picture.rgba.get(bytes.clone()).unwrap_or_default();
        let without = bare.rgba.get(bytes).unwrap_or_default();
        if with
            .iter()
            .zip(without)
            .any(|(one, other)| one.abs_diff(*other) >= LEAST_CONTRAST)
        {
            return true;
        }
    }
    false
}

/// A letter with its place in the text of its box.
type Piece = (usize, String, PageLetter);

/// The lines of a page in the order of the mail, which is the order for reading.
///
/// Only what can be seen in `picture` counts. Otherwise a mail could put words
/// between others that the user copies without knowing.
pub fn lines(
    document: &BaseDocument,
    picture: &Bitmap,
    bare: &Bitmap,
    scale: f32,
) -> Vec<PageLine> {
    let mut lines = Vec::new();
    let mut left = MOST_PAGE_LETTERS;
    let mut pixels = MOST_PIXELS;
    document.visit(|_, node| {
        let has_text = node
            .element_data()
            .is_some_and(|element| element.inline_layout_data.is_some());
        if !has_text || left == 0 {
            return;
        }
        let cut = window(document, node.id);
        // One list of letters for each line of the box.
        let mut read: Vec<(usize, PageLine, Vec<Piece>)> = Vec::new();
        read_box(document, node, |seen| {
            if left == 0 || pixels == 0 {
                return;
            }
            left -= 1;
            let is_cut = !(cut[0]..=cut[2]).contains(&f32::midpoint(seen.left, seen.right))
                || !(cut[1]..=cut[3]).contains(&(seen.baseline - seen.size / 4.0));
            // Not the whole line, which can have a border, and nothing of the lines
            // above and below. A line without a height has no edges to go by.
            let (top, bottom) = match seen.height >= seen.size / 2.0 {
                true => (seen.top, seen.top + seen.height),
                false => (f32::MIN, f32::MAX),
            };
            let place = [
                seen.left,
                (seen.baseline - seen.size).max(top),
                seen.right,
                (seen.baseline + seen.size / 3.0).min(bottom),
            ];
            let place = place.map(|side| side * scale);
            let is_space = seen.text.trim().is_empty();
            if is_cut || !(is_space || is_drawn(picture, bare, place, &mut pixels)) {
                return;
            }
            let Ok(bytes) = u16::try_from(seen.text.len()) else {
                return;
            };
            if seen.text.contains('\n') {
                return;
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_visible_region_spends_the_pixel_budget() {
        let picture = Bitmap {
            width: 1,
            height: 1,
            rgba: vec![255; 4],
        };
        let bare = Bitmap {
            width: 1,
            height: 1,
            rgba: vec![0; 4],
        };
        let mut budget = 1;
        assert!(!is_drawn(
            &picture,
            &bare,
            [2.0, 0.0, 3.0, 1.0],
            &mut budget
        ));
        assert_eq!(budget, 1);
        assert!(is_drawn(&picture, &bare, [0.0, 0.0, 1.0, 1.0], &mut budget));
        assert_eq!(budget, 0);
    }
}
