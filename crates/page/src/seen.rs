//! Reads a page the way an eye does: letters that stand close together are a word,
//! whatever boxes of the mail they come from.

use barre_mime::Place;
use blitz_dom::{BaseDocument, Node};
use parley::PositionedLayoutItem;

use crate::shown::has_text;

/// A gap smaller than this part of the letters is no space.
const GAP: f32 = 0.18;
/// Letters whose middle lies this close in height stand in one line.
const SAME_LINE: f32 = 0.35;
/// The middle of small letters lies this far above the line they stand on.
const MIDDLE: f32 = 0.3;
/// Such a color cannot be told from none.
const FAINT: f32 = 0.05;

pub struct Letter {
    text: String,
    left: f32,
    right: f32,
    middle: f32,
    size: f32,
    /// Whether a click on it opens a link.
    on_link: bool,
}

/// All letters of a page, from top to bottom.
pub struct Letters(Vec<Letter>);

impl Letters {
    pub fn of(document: &BaseDocument) -> Self {
        let mut all = Vec::new();
        document.visit(|_, node| read_box(document, node, &mut all));
        all.sort_by(|one, other| one.middle.total_cmp(&other.middle));
        Self(all)
    }

    pub fn mark(&mut self, places: &[Place]) {
        for place in places {
            for letter in self.between(place) {
                letter.on_link |= letter.lies_on(place);
            }
        }
    }

    /// The words on a link. A word goes on into the link next to it, but not into
    /// text that is no link.
    pub fn on(&mut self, places: &[Place]) -> String {
        let mut words = String::new();
        for place in places {
            let band: Vec<&Letter> = self.between(place).iter().collect();
            for line in band.chunk_by(|one, next| next.middle - one.middle <= next.size * SAME_LINE)
            {
                read_line(line, place, &mut words);
            }
        }
        words
    }

    fn between(&mut self, place: &Place) -> &mut [Letter] {
        let bottom = place.y + place.height;
        let start = self.0.partition_point(|letter| letter.middle < place.y);
        let end = self.0.partition_point(|letter| letter.middle <= bottom);
        self.0.get_mut(start..end).unwrap_or_default()
    }
}

impl Letter {
    fn lies_on(&self, place: &Place) -> bool {
        let center = f32::midpoint(self.left, self.right);
        (place.x..=place.x + place.width).contains(&center)
            && (place.y..=place.y + place.height).contains(&self.middle)
    }
}

fn read_line(line: &[&Letter], place: &Place, words: &mut String) {
    let mut line: Vec<_> = line.iter().filter(|letter| letter.on_link).collect();
    line.sort_by(|one, other| one.left.total_cmp(&other.left));
    let is_close =
        |one: &&&Letter, next: &&&Letter| next.left - one.right <= one.size.max(next.size) * GAP;
    for word in line.chunk_by(is_close) {
        if word.iter().any(|letter| letter.lies_on(place)) {
            words.extend(word.iter().map(|letter| letter.text.as_str()));
            words.push('\n');
        }
    }
}

/// Text lies in the box around it, not in the element that it belongs to.
fn read_box(document: &BaseDocument, node: &Node, letters: &mut Vec<Letter>) {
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
    for line in inline.layout.lines() {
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
                let text = inline.text.get(cluster.text_range()).unwrap_or_default();
                if !is_seen || text.trim().is_empty() {
                    continue;
                }
                let size = run.font_size() / scale;
                letters.push(Letter {
                    text: text.to_owned(),
                    left: left + start.min(x) / scale,
                    right: left + start.max(x) / scale,
                    middle: top + part.baseline() / scale - size * MIDDLE,
                    size,
                    on_link: false,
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
