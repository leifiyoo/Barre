//! Which letters each glyph of a page stands for. The painting only says which
//! glyphs it draws.

use std::collections::HashMap;

use blitz_dom::BaseDocument;
use parley::PositionedLayoutItem;

/// The file of a font, the number of the face in it, and a glyph.
pub type Key = (u64, u32, u32);

#[derive(Default)]
pub struct Word {
    pub text: String,
    /// A further glyph of the letters before it, such as an accent.
    pub follows: bool,
}

pub fn of(document: &BaseDocument) -> HashMap<Key, Word> {
    let mut words: HashMap<Key, Word> = HashMap::new();
    document.visit(|_, node| {
        let inline = node.element_data();
        let Some(inline) = inline.and_then(|element| element.inline_layout_data.as_ref()) else {
            return;
        };
        for line in inline.layout.lines() {
            let mut seen = usize::MAX;
            for item in line.items() {
                let PositionedLayoutItem::GlyphRun(part) = item else {
                    continue;
                };
                let run = part.run();
                // A run of several styles comes more than once.
                if std::mem::replace(&mut seen, run.index()) == run.index() {
                    continue;
                }
                let font = run.font();
                // The first glyph of what is being collected, and its letters.
                let mut open: Option<(Vec<u32>, String)> = None;
                for cluster in run.clusters() {
                    let text = inline.text.get(cluster.text_range()).unwrap_or_default();
                    let glyphs: Vec<u32> = cluster.glyphs().map(|glyph| glyph.id).collect();
                    // The other letters of a ligature bring no glyph of their own.
                    if cluster.is_ligature_continuation() || glyphs.is_empty() {
                        if let Some((_, letters)) = &mut open {
                            letters.push_str(text);
                        }
                        continue;
                    }
                    keep(&mut words, font.data.id(), font.index, open.take());
                    open = Some((glyphs, text.to_owned()));
                }
                keep(&mut words, font.data.id(), font.index, open);
            }
        }
    });
    words
}

fn keep(words: &mut HashMap<Key, Word>, font: u64, face: u32, cluster: Option<(Vec<u32>, String)>) {
    let Some((glyphs, mut text)) = cluster else {
        return;
    };
    // A break at the end of a line is no letter.
    text.retain(|one| !one.is_control());
    for (at, glyph) in glyphs.into_iter().enumerate() {
        let word = words.entry((font, face, glyph)).or_default();
        // Two letters can look the same. The first one that says something wins.
        if at == 0 && word.text.is_empty() {
            word.text.clone_from(&text);
            word.follows = false;
        } else if at > 0 && word.text.is_empty() {
            word.follows = true;
        }
    }
}
