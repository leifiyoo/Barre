use barre_mime::{Link, PageLink, link};
use blitz_dom::{BaseDocument, BoundingRect, NodeData, NodeId};

use crate::shown::{has_text, hides_all, is_shown};

const MOST: usize = 2_000;
/// Far more than anyone reads aloud.
const LONGEST_TEXT: usize = 300;
const DEEPEST: usize = 200;

/// Every link that can be seen, in the order of the page.
pub fn all(document: &BaseDocument, strip: bool) -> Vec<PageLink> {
    let texts = texts(document);
    let found = document.query_selector_all("a[href]").unwrap_or_default();
    let found = found.into_iter().filter(|&id| is_shown(document, id));
    found
        .filter_map(|id| {
            let mut inside = Inside::default();
            inside.visit(document, id, 0);
            let href = attribute(document, id, "href")?;
            let place = inside.place?;
            let over = texts
                .iter()
                .filter(|text| text.lies_over(document, id, &place));
            let words: Vec<&str> = over.map(|text| text.words.as_str()).collect();
            let link = judge(href, &inside.words, &words.join("\n"), strip)?;
            let words: Vec<_> = inside.words.split_whitespace().collect();
            let mut text = words.join(" ");
            text.truncate(text.floor_char_boundary(LONGEST_TEXT));
            Some(PageLink {
                x: place.x as f32,
                y: place.y as f32,
                width: place.width as f32,
                height: place.height as f32,
                text,
                link,
            })
        })
        .take(MOST)
        .collect()
}

/// Two texts next to each other must not become one word, so both are judged alone.
fn judge(href: &str, inside: &str, over: &str, strip: bool) -> Option<Link> {
    let mut link = link(href, inside, strip)?;
    if link.warning.is_none() && !over.is_empty() {
        link.warning = barre_mime::link(href, over, strip)?.warning;
    }
    Some(link)
}

fn attribute<'a>(document: &'a BaseDocument, id: NodeId, name: &str) -> Option<&'a str> {
    let element = document.get_node(id)?.element_data()?;
    let mut all = element.attrs().iter();
    all.find(|one| &*one.name.local == name)
        .map(|one| &*one.value)
}

/// Text in a box that can be larger than its place, such as one with a height of
/// zero.
struct Text {
    words: String,
    block: NodeId,
    place: BoundingRect,
}

fn texts(document: &BaseDocument) -> Vec<Text> {
    let blocks = document.query_selector_all("body *").unwrap_or_default();
    let blocks = blocks.into_iter().filter_map(|block| {
        let node = document.get_node(block)?;
        if node.display_style()?.is_inline_flow() || !has_text(document, block) {
            return None;
        }
        let mut words = String::new();
        for &child in &node.children {
            if let NodeData::Text(text) = &document.get_node(child)?.data {
                words.push_str(&text.content);
            }
        }
        if words.trim().is_empty() {
            return None;
        }
        let mut place = document.get_client_bounding_rect(block)?;
        let inner = node.final_layout().scrollable_overflow_rect;
        place.width = place.width.max(f64::from(inner.right()));
        place.height = place.height.max(f64::from(inner.bottom()));
        Some(Text {
            words,
            block,
            place,
        })
    });
    blocks.collect()
}

impl Text {
    /// Boxes around the link and inside it do not count. Lines next to each other
    /// may touch.
    fn lies_over(&self, document: &BaseDocument, link: NodeId, place: &BoundingRect) -> bool {
        let across = (self.place.x + self.place.width).min(place.x + place.width)
            - self.place.x.max(place.x);
        let down = (self.place.y + self.place.height).min(place.y + place.height)
            - self.place.y.max(place.y);
        across > 2.0
            && down > self.place.height.min(place.height) / 2.0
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

/// What a link shows, and where. A link around a table has no size of its own.
#[derive(Default)]
struct Inside {
    words: String,
    place: Option<BoundingRect>,
}

impl Inside {
    fn visit(&mut self, document: &BaseDocument, id: NodeId, depth: usize) {
        let Some(node) = document.get_node(id) else {
            return;
        };
        if let NodeData::Text(text) = &node.data {
            if node.parent.is_some_and(|parent| has_text(document, parent)) {
                self.words.push_str(&text.content);
            }
            return;
        }
        let Some(display) = node.display_style() else {
            return;
        };
        if depth > DEEPEST || hides_all(node) {
            return;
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
            self.visit(document, child, depth + 1);
        }
        if apart {
            self.words.push('\n');
        }
    }

    fn cover(&mut self, document: &BaseDocument, id: NodeId) {
        let place = document.get_client_bounding_rect(id);
        let Some(place) = place.filter(|place| place.width >= 1.0 && place.height >= 1.0) else {
            return;
        };
        self.place = Some(match self.place.take() {
            Some(before) => before.union(place),
            None => place,
        });
    }
}
