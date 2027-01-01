use barre_mime::{Link, PageLink, Place, link};
use blitz_dom::{BaseDocument, BoundingRect, NodeData, NodeId};

use crate::attribute;
use crate::seen::Letters;
use crate::shown::{has_text, hides_all, is_shown};

const MOST: usize = 2_000;
/// Far more than anyone reads aloud.
const LONGEST_TEXT: usize = 300;
const DEEPEST: usize = 200;

/// Every link that can be seen, in the order of the page. `None` if one of them
/// goes too deep to be judged.
pub fn all(document: &BaseDocument, strip: bool) -> Option<Vec<PageLink>> {
    let ids = document.query_selector_all("a[href]").unwrap_or_default();
    if ids.is_empty() {
        return Some(Vec::new());
    }
    let texts = texts(document)?;
    let mut letters = Letters::of(document);
    let mut found = Vec::new();
    let mut room = MOST;
    for id in ids {
        if room == 0 {
            break;
        }
        if !is_shown(document, id) {
            continue;
        }
        let mut inside = Inside::default();
        inside.visit(document, id, 0)?;
        inside.places.truncate(room);
        if inside.places.is_empty() {
            continue;
        }
        room -= inside.places.len();
        letters.mark(&inside.places);
        found.push((id, inside));
    }
    let links = found.into_iter().filter_map(|(id, inside)| {
        let href = attribute(document, id, "href")?;
        let over = texts
            .iter()
            .filter(|text| text.lies_over(document, id, &inside.places));
        let mut around: Vec<&str> = over.map(|text| text.words.as_str()).collect();
        let read = letters.on(&inside.places);
        around.push(&read);
        let link = judge(href, &inside.words, &around.join("\n"), strip)?;
        let words: Vec<_> = inside.words.split_whitespace().collect();
        let mut text = words.join(" ");
        text.truncate(text.floor_char_boundary(LONGEST_TEXT));
        Some(PageLink {
            places: inside.places,
            text,
            link,
        })
    });
    Some(links.collect())
}

/// `over` is what lies on the link: text of other boxes, and the words as they are
/// read. Two texts next to each other must not become one word, so both are judged
/// alone.
fn judge(href: &str, inside: &str, over: &str, strip: bool) -> Option<Link> {
    let mut link = link(href, inside, strip)?;
    if link.warning.is_none() && !over.is_empty() {
        link.warning = barre_mime::link(href, over, strip)?.warning;
    }
    Some(link)
}

/// Text in a box that can be larger than its place, such as one with a height of
/// zero.
struct Text {
    words: String,
    block: NodeId,
    place: BoundingRect,
}

fn texts(document: &BaseDocument) -> Option<Vec<Text>> {
    let mut texts = Vec::new();
    let blocks = document.query_selector_all("body, body *");
    for block in blocks.unwrap_or_default() {
        let Some(node) = document.get_node(block) else {
            continue;
        };
        if node.display_style().is_none_or(|it| it.is_inline_flow()) {
            continue;
        }
        let mut words = String::new();
        read_line(document, block, &mut words, 0)?;
        if words.trim().is_empty() {
            continue;
        }
        let Some(mut place) = document.get_client_bounding_rect(block) else {
            continue;
        };
        let inner = node.final_layout().scrollable_overflow_rect;
        let right = place.x + place.width.max(f64::from(inner.right()));
        let bottom = place.y + place.height.max(f64::from(inner.bottom()));
        place.x += f64::from(inner.left().min(0.0));
        place.y += f64::from(inner.top().min(0.0));
        (place.width, place.height) = (right - place.x, bottom - place.y);
        texts.push(Text {
            words,
            block,
            place,
        });
    }
    Some(texts)
}

/// The text of a block without that of the blocks inside it.
fn read_line(document: &BaseDocument, id: NodeId, words: &mut String, depth: usize) -> Option<()> {
    if depth > DEEPEST {
        return None;
    }
    let Some(node) = document.get_node(id) else {
        return Some(());
    };
    let readable = has_text(document, id);
    for &child in &node.children {
        let Some(inner) = document.get_node(child) else {
            continue;
        };
        if let NodeData::Text(text) = &inner.data {
            if readable {
                words.push_str(&text.content);
            }
        } else if inner.display_style().is_some_and(|it| it.is_inline_flow()) {
            read_line(document, child, words, depth + 1)?;
        }
    }
    Some(())
}

impl Text {
    /// Boxes around the link and inside it do not count. Lines next to each other
    /// may touch.
    fn lies_over(&self, document: &BaseDocument, link: NodeId, places: &[Place]) -> bool {
        let covers = |place: &Place| {
            let [x, y, width, height] =
                [place.x, place.y, place.width, place.height].map(f64::from);
            let across = (self.place.x + self.place.width).min(x + width) - self.place.x.max(x);
            let down = (self.place.y + self.place.height).min(y + height) - self.place.y.max(y);
            across > 2.0 && down > self.place.height.min(height) / 2.0
        };
        places.iter().any(covers)
            && !is_inside(document, self.block, link)
            && !is_inside(document, link, self.block)
    }
}

fn is_inside(document: &BaseDocument, id: NodeId, outer: NodeId) -> bool {
    let mut place = Some(id);
    while let Some(id) = place {
        if id == outer {
            return true;
        }
        place = document.get_node(id).and_then(|node| node.parent);
    }
    false
}

/// What a link shows, and where: one place for each line and box. A single one around
/// all lines would cover the links before and after it.
#[derive(Default)]
struct Inside {
    words: String,
    places: Vec<Place>,
}

impl Inside {
    /// `None` if it goes too deep. What is not read could name another target.
    fn visit(&mut self, document: &BaseDocument, id: NodeId, depth: usize) -> Option<()> {
        let Some(node) = document.get_node(id) else {
            return Some(());
        };
        if let NodeData::Text(text) = &node.data {
            if node.parent.is_some_and(|parent| has_text(document, parent)) {
                self.words.push_str(&text.content);
            }
            return Some(());
        }
        let Some(display) = node.display_style().filter(|_| !hides_all(node)) else {
            return Some(());
        };
        if depth > DEEPEST {
            return None;
        }
        let shown = is_shown(document, id);
        if shown {
            self.cover(document, id);
        }
        // Two boxes are two words, however close they stand.
        let apart = !display.is_inline_flow();
        if apart {
            self.words.push('\n');
        }
        if let Some(alt) = attribute(document, id, "alt").filter(|_| shown) {
            self.words.push_str(&format!("\n{alt}\n"));
        }
        for &child in &node.children {
            self.visit(document, child, depth + 1)?;
        }
        if apart {
            self.words.push('\n');
        }
        Some(())
    }

    /// Boxes come before what is in them, so most of the parts are covered already.
    fn cover(&mut self, document: &BaseDocument, id: NodeId) {
        for place in document.node_client_rects(id) {
            let place = Place {
                x: place.x as f32,
                y: place.y as f32,
                width: place.width as f32,
                height: place.height as f32,
            };
            let is_large = place.width >= 1.0 && place.height >= 1.0;
            if is_large && !self.places.iter().any(|one| holds(one, &place)) {
                self.places.push(place);
            }
        }
    }
}

fn holds(outer: &Place, inner: &Place) -> bool {
    /// Places are rounded.
    const SLACK: f32 = 0.5;
    outer.x <= inner.x + SLACK
        && outer.y <= inner.y + SLACK
        && outer.x + outer.width >= inner.x + inner.width - SLACK
        && outer.y + outer.height >= inner.y + inner.height - SLACK
}
