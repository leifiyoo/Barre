//! There is no spell checker yet, so nothing is underlined.

use std::ops::Range;

/// The word list of one language. None exists here.
pub struct Speller;

/// Always empty.
pub fn spellers() -> Vec<Speller> {
    Vec::new()
}

impl Speller {
    pub fn language(&self) -> &str {
        ""
    }

    pub fn check(&self, _text: &str) -> Vec<Range<usize>> {
        Vec::new()
    }

    pub fn suggest(&self, _word: &str) -> Vec<String> {
        Vec::new()
    }

    pub fn add(&self, _word: &str) {}
}
