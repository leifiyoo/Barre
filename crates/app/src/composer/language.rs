//! Which words of a mail are spelled wrong. A mail can be in several languages,
//! so each line is checked with the word list that fits it best.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;

/// Lines that are remembered. A change to one line leaves the others as they
/// were, and they need not be checked again.
const REMEMBERED: usize = 500;

/// The word list of one language.
pub trait Dictionary {
    fn check(&self, line: &str) -> Vec<Range<usize>>;
    fn suggest(&self, word: &str) -> Vec<String>;
    fn add(&self, word: &str);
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
        for line in text.split_inclusive('\n') {
            let found = self.line(line.trim_end_matches(['\n', '\r']));
            wrong.extend((found.wrong.iter()).map(|range| start + range.start..start + range.end));
            start += line.len();
        }
        wrong
    }

    /// The word list with the fewest unknown words wins, the preferred one if
    /// two know as many.
    fn line(&self, text: &str) -> Line {
        if let Some(line) = self.lines.borrow().get(text) {
            return line.clone();
        }
        let mut best: Option<Line> = None;
        for (language, dictionary) in self.dictionaries.iter().enumerate() {
            let mut wrong = dictionary.check(text);
            wrong.retain(|range| !in_address(text, range));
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
        if lines.len() >= REMEMBERED {
            lines.clear();
        }
        lines.insert(text.to_owned(), line.clone());
        line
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
mod tests {
    use std::rc::Rc;

    use super::*;

    /// Knows the words it was given and those added to it.
    struct Words {
        known: RefCell<Vec<&'static str>>,
        name: &'static str,
        checks: Rc<RefCell<usize>>,
    }

    impl Dictionary for Words {
        fn check(&self, line: &str) -> Vec<Range<usize>> {
            *self.checks.borrow_mut() += 1;
            let known = self.known.borrow();
            (line.split(|c: char| !c.is_alphabetic()))
                .filter(|word| !word.is_empty() && !known.contains(word))
                .map(|word| {
                    let start = word.as_ptr() as usize - line.as_ptr() as usize;
                    start..start + word.len()
                })
                .collect()
        }

        fn suggest(&self, _: &str) -> Vec<String> {
            vec![self.name.to_owned()]
        }

        fn add(&self, word: &str) {
            self.known.borrow_mut().push(word.to_owned().leak());
        }
    }

    fn german_and_english() -> (Languages<Words>, Rc<RefCell<usize>>) {
        let checks = Rc::new(RefCell::new(0));
        let words = |name, known: &[&'static str]| Words {
            known: RefCell::new(known.to_vec()),
            name,
            checks: checks.clone(),
        };
        let languages = Languages::new(vec![
            words("de", &["Hallo", "bis", "morgen", "Grüße"]),
            words("en", &["see", "you", "soon", "also"]),
        ]);
        (languages, checks)
    }

    fn words<'a>(text: &'a str, ranges: &[Range<usize>]) -> Vec<&'a str> {
        (ranges.iter())
            .filter_map(|range| text.get(range.clone()))
            .collect()
    }

    #[test]
    fn each_line_has_its_own_language() {
        let (languages, _) = german_and_english();
        let text = "Hallo, bis morgn\r\n\nsee you sooon\nGrüße";
        let wrong = languages.wrong(text);
        assert_eq!(words(text, &wrong), ["morgn", "sooon"]);
        assert_eq!(languages.suggest("morgn"), ["de"]);
        assert_eq!(languages.suggest("sooon"), ["en"]);
    }

    #[test]
    fn a_line_is_checked_once() {
        let (languages, checks) = german_and_english();
        languages.wrong("see you\nsee you");
        let after_one = *checks.borrow();
        languages.wrong("see you\nsee you");
        assert_eq!(*checks.borrow(), after_one);
    }

    #[test]
    fn an_added_word_is_right_in_every_language() {
        let (languages, _) = german_and_english();
        assert_eq!(languages.wrong("Hallo Zorp").len(), 1);
        languages.add("Zorp");
        assert!(languages.wrong("Hallo Zorp").is_empty());
        assert!(languages.wrong("see Zorp").is_empty());
    }

    #[test]
    fn addresses_and_links_are_no_words() {
        let (languages, _) = german_and_english();
        let text = "Hallo xy@ab.de https://qq.de/zz www.kk.de morgn";
        assert_eq!(words(text, &languages.wrong(text)), ["morgn"]);
    }

    #[test]
    fn without_a_word_list_nothing_is_wrong() {
        let languages = Languages::<Words>::new(Vec::new());
        assert!(languages.wrong("anything").is_empty());
        assert!(languages.suggest("anything").is_empty());
    }
}
