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
    lines: RefCell<HashMap<String, Line>>,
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
        if let Some(line) = self.lines.borrow().get(text) {
            return line.clone();
        }
        let mut best: Option<Line> = None;
        let known = self.has_the_language_of(text);
        for (language, dictionary) in self.dictionaries.iter().enumerate() {
            if !known {
                break;
            }
            let mut wrong = dictionary.check(text);
            wrong.retain(|range| !in_address(text, range) && !is_prefix(text, range));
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
        let mut lines = self.lines.borrow_mut();
        if lines.len() >= room {
            lines.clear();
        }
        lines.insert(text.to_owned(), line.clone());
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
        let language = self.lines.borrow().iter().find_map(|(text, line)| {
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
        self.lines.borrow_mut().clear();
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
fn in_address(text: &str, range: &Range<usize>) -> bool {
    let before = text.get(..range.start).unwrap_or_default();
    let start = before.len()
        - before
            .chars()
            .rev()
            .take_while(|c| !c.is_whitespace())
            .map(char::len_utf8)
            .sum::<usize>();
    let around = text.get(start..).unwrap_or_default();
    let around = around.split_whitespace().next().unwrap_or_default();
    around.contains('@') || around.contains("://") || around.contains("www.")
}

#[cfg(test)]
mod tests;
