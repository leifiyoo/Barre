use barre_mime::{PageLink, link};
use blitz_dom::{BaseDocument, NodeData, NodeId};

const MOST: usize = 2_000;
/// Far more than anyone reads aloud.
const LONGEST_TEXT: usize = 300;
const DEEPEST: usize = 200;

/// Every link that can be seen, in the order of the page.
pub fn all(document: &BaseDocument, strip: bool) -> Vec<PageLink> {
    let found = document.query_selector_all("a[href]").unwrap_or_default();
    let found = found.into_iter().filter(|&id| is_shown(document, id));
    found
        .filter_map(|id| {
            let mut inside = Inside::default();
            inside.visit(document, id, 0);
            let href = attribute(document, id, "href")?;
            let link = link(href, &inside.words, strip)?;
            let (left, top, right, bottom) = inside.place?;
            let words: Vec<_> = inside.words.split_whitespace().collect();
            let mut text = words.join(" ");
            text.truncate(text.floor_char_boundary(LONGEST_TEXT));
            Some(PageLink {
                x: left as f32,
                y: top as f32,
                width: (right - left) as f32,
                height: (bottom - top) as f32,
                text,
                link,
            })
        })
        .take(MOST)
        .collect()
}

/// False inside something with `display: none`, which gets no style at all.
pub fn is_shown(document: &BaseDocument, id: NodeId) -> bool {
    let node = document.get_node(id);
    node.and_then(|node| node.display_style())
        .is_some_and(|display| !display.is_none())
}

fn attribute<'a>(document: &'a BaseDocument, id: NodeId, name: &str) -> Option<&'a str> {
    let element = document.get_node(id)?.element_data()?;
    let mut all = element.attrs().iter();
    all.find(|one| &*one.name.local == name)
        .map(|one| &*one.value)
}

/// What a link shows, and where. A link around a table has no size of its own.
#[derive(Default)]
struct Inside {
    words: String,
    place: Option<(f64, f64, f64, f64)>,
}

impl Inside {
    fn visit(&mut self, document: &BaseDocument, id: NodeId, depth: usize) {
        let Some(node) = document.get_node(id) else {
            return;
        };
        if let NodeData::Text(text) = &node.data {
            self.words.push_str(&text.content);
            return;
        }
        let Some(display) = node.display_style().filter(|display| !display.is_none()) else {
            return;
        };
        if depth > DEEPEST {
            return;
        }
        self.cover(document, id);
        // Two boxes are two words, however close they stand.
        let apart = !display.is_inline_flow();
        if apart {
            self.words.push('\n');
        }
        if let Some(alt) = attribute(document, id, "alt") {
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
        let (right, bottom) = (place.x + place.width, place.y + place.height);
        let new = (place.x, place.y, right, bottom);
        self.place = Some(self.place.map_or(new, |old| {
            (
                old.0.min(new.0),
                old.1.min(new.1),
                old.2.max(new.2),
                old.3.max(new.3),
            )
        }));
    }
}
