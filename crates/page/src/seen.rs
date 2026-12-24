//! Reads a page the way an eye does: letters that stand close together are a word,
//! whatever boxes of the mail they come from.

use barre_mime::Place;
use blitz_dom::BaseDocument;

use crate::letters::{Seen, read_box};

/// A gap smaller than this part of the letters is no space.
const GAP: f32 = 0.18;
/// Letters whose middle lies this close in height stand in one line.
const SAME_LINE: f32 = 0.35;
/// The middle of small letters lies this far above the line they stand on.
const MIDDLE: f32 = 0.3;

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
        document.visit(|_, node| read_box(document, node, |seen| all.extend(Letter::of(&seen))));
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
    /// `None` for a space.
    fn of(seen: &Seen<'_>) -> Option<Self> {
        (!seen.text.trim().is_empty()).then(|| Self {
            text: seen.text.to_owned(),
            left: seen.left,
            right: seen.right,
            middle: seen.baseline - seen.size * MIDDLE,
            size: seen.size,
            on_link: false,
        })
    }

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
