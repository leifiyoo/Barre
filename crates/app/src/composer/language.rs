//! Which words of a mail are spelled wrong. A mail can be in several languages,
//! so each line is checked with the word list that fits it best.
//!
//! Without the list for German or for English, its words would all look wrong.
//! Then only lines that are clearly in a language with a list are checked.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;

/// Lines that are remembered. A change to one line leaves the others as they
/// were, and they need not be checked again. A longer text keeps twice as many
/// as it has, or each key would check all of them again.
const REMEMBERED: usize = 500;
/// Previous versions of a long paragraph must not keep growing with each key.
const CACHE_BYTES: usize = 4 * 1024 * 1024;

/// Words that nearly every sentence has, and that the other language does not.
const COMMON: [(&str, &str); 2] = [
    (
        "de",
        "und der das ich du wir nicht ist mit für auf ein eine zu von den dem dir mir sie ihr \
         bitte danke hallo liebe viele grüße auch noch bei",
    ),
    (
        "en",
        "the and you of to for is are with from this that your have be we it please thanks \
         hello dear not will can",
    ),
];

/// Stand before a subject and are in no word list.
const PREFIXES: [&str; 5] = ["re", "fwd", "fw", "aw", "wg"];

/// The word list of one language.
pub trait Dictionary {
    fn check(&self, line: &str) -> Vec<Range<usize>>;
    fn suggest(&self, word: &str) -> Vec<String>;
    fn add(&self, word: &str);
    /// Such as `de`.
    fn language(&self) -> &str;
}

#[derive(Clone)]
struct Line {
    /// The index of the word list that fits.
    language: usize,
    wrong: Vec<Range<usize>>,
}

/// The word lists, the preferred one first.
pub struct Languages<D> {
    dictionaries: Vec<D>,
    lines: RefCell<Cache>,
}

#[derive(Default)]
struct Cache {
    lines: HashMap<String, Line>,
    bytes: usize,
}

impl Cache {
    fn insert(&mut self, text: &str, line: &Line, room: usize, budget: usize) {
        let cost = size_of::<(String, Line)>()
            .saturating_add(text.len())
            .saturating_add(size_of_val(line.wrong.as_slice()));
        if cost > budget {
            return;
        }
        if self.lines.len() >= room || self.bytes > budget - cost {
            self.lines.clear();
            self.bytes = 0;
        }
        self.lines.insert(text.to_owned(), line.clone());
        self.bytes += cost;
    }
}

impl<D: Dictionary> Languages<D> {
    pub fn new(dictionaries: Vec<D>) -> Self {
        Self {
            dictionaries,
            lines: RefCell::default(),
        }
    }

    /// The byte ranges of the misspelled words in `text`, in order.
    pub fn wrong(&self, text: &str) -> Vec<Range<usize>> {
        let mut start = 0;
        let mut wrong = Vec::new();
        let room = REMEMBERED.max(2 * text.lines().count());
        for line in text.split_inclusive('\n') {
            let found = self.line(line.trim_end_matches(['\n', '\r']), room);
            wrong.extend((found.wrong.iter()).map(|range| start + range.start..start + range.end));
            start += line.len();
        }
        wrong
    }

    /// The word list with the fewest unknown words wins, the preferred one if
    /// two know as many.
    fn line(&self, text: &str, room: usize) -> Line {
        if let Some(line) = self.lines.borrow().lines.get(text) {
            return line.clone();
        }
        let mut best: Option<Line> = None;
        let known = self.has_the_language_of(text);
        let addresses = address_ranges(text);
        for (language, dictionary) in self.dictionaries.iter().enumerate() {
            if !known {
                break;
            }
            let mut wrong = dictionary.check(text);
            wrong.retain(|range| {
                let next = addresses.partition_point(|token| token.end <= range.start);
                let in_address = addresses
                    .get(next)
                    .is_some_and(|token| token.contains(&range.start));
                !in_address && !is_prefix(text, range)
            });
            if best
                .as_ref()
                .is_none_or(|best| wrong.len() < best.wrong.len())
            {
                best = Some(Line { language, wrong });
            }
            if best.as_ref().is_some_and(|best| best.wrong.is_empty()) {
                break;
            }
        }
        let line = best.unwrap_or(Line {
            language: 0,
            wrong: Vec::new(),
        });
        self.lines
            .borrow_mut()
            .insert(text, &line, room, CACHE_BYTES);
        line
    }

    /// False if `text` may be in a language whose list is missing.
    fn has_the_language_of(&self, text: &str) -> bool {
        let installed = |language: &str| {
            let mut all = self.dictionaries.iter();
            all.any(|one| one.language() == language)
        };
        if COMMON.iter().all(|(language, _)| installed(language)) {
            return true;
        }
        let words: Vec<_> = text
            .split(|c: char| !c.is_alphabetic())
            .map(str::to_lowercase)
            .collect();
        let speaks = |common: &str| {
            let mut common = common.split_whitespace();
            common.any(|one| words.iter().any(|word| word == one))
        };
        let spoken = |wanted: bool| {
            let mut all = COMMON.iter();
            all.any(|(language, common)| installed(language) == wanted && speaks(common))
        };
        spoken(true) && !spoken(false)
    }

    /// From the word list of the line in which `word` was found to be wrong.
    pub fn suggest(&self, word: &str) -> Vec<String> {
        let language = self.lines.borrow().lines.iter().find_map(|(text, line)| {
            let found = (line.wrong.iter()).any(|range| text.get(range.clone()) == Some(word));
            found.then_some(line.language)
        });
        self.dictionaries
            .get(language.unwrap_or(0))
            .map(|dictionary| dictionary.suggest(word))
            .unwrap_or_default()
    }

    /// Accepts `word` in every language.
    pub fn add(&self, word: &str) {
        for dictionary in &self.dictionaries {
            dictionary.add(word);
        }
        *self.lines.borrow_mut() = Cache::default();
    }
}

/// `Re:`, `AW:` and the like.
fn is_prefix(text: &str, range: &Range<usize>) -> bool {
    let word = text.get(range.clone()).unwrap_or_default();
    let after = text.get(range.end..).unwrap_or_default();
    let word = word.trim_end_matches(':');
    PREFIXES.iter().any(|one| word.eq_ignore_ascii_case(one))
        && (text
            .get(range.clone())
            .is_some_and(|all| all.ends_with(':'))
            || after.starts_with(':'))
}

/// Parts of a mail address or a link are no words.
fn address_ranges(text: &str) -> Vec<Range<usize>> {
    text.split_whitespace()
        .filter(|token| token.contains('@') || token.contains("://") || token.contains("www."))
        .map(|token| {
            // split_whitespace returns slices of this very string.
            let start = token.as_ptr().addr() - text.as_ptr().addr();
            start..start + token.len()
        })
        .collect()
}

#[cfg(test)]
mod tests;
