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

    fn language(&self) -> &str {
        self.name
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
fn the_start_of_a_subject_is_never_wrong() {
    let (languages, _) = german_and_english();
    for subject in [
        "Re: see you",
        "Fwd: see you",
        "AW: bis morgen",
        "Re: Fwd: soon",
    ] {
        assert!(languages.wrong(subject).is_empty(), "{subject}");
    }
    assert_eq!(languages.wrong("see you Fwd").len(), 1);
}

#[test]
fn a_language_without_a_list_is_left_alone() {
    let german = Words {
        known: RefCell::new(vec!["ich", "komme", "und"]),
        name: "de",
        checks: Rc::default(),
    };
    let languages = Languages::new(vec![german]);
    for english in ["Fwd: Photos from Saturday", "Photos", "see you and the dog"] {
        assert!(languages.wrong(english).is_empty(), "{english}");
    }
    let text = "ich komme und bleibbe";
    assert_eq!(words(text, &languages.wrong(text)), ["bleibbe"]);
}

/// A long quoted mail has more lines than are kept for short ones.
#[test]
fn a_long_text_is_not_checked_again() {
    let (languages, checks) = german_and_english();
    let text: String = (0..600).map(|at| format!("see you {at}\n")).collect();
    languages.wrong(&text);
    let first = *checks.borrow();
    languages.wrong(&text);
    assert_eq!(*checks.borrow(), first);
}

#[test]
fn without_a_word_list_nothing_is_wrong() {
    let languages = Languages::<Words>::new(Vec::new());
    assert!(languages.wrong("anything").is_empty());
    assert!(languages.suggest("anything").is_empty());
}

#[test]
fn the_cache_limits_previous_text_as_well_as_line_count() {
    let line = Line {
        language: 0,
        wrong: std::iter::once(0..2).collect(),
    };
    let allowed = size_of::<(String, Line)>() + size_of_val(line.wrong.as_slice()) + 8;
    let mut cache = Cache::default();
    cache.insert("first", &line, 500, allowed);
    cache.insert("second", &line, 500, allowed);
    assert!(!cache.lines.contains_key("first"));
    assert!(cache.lines.contains_key("second") && cache.bytes <= allowed);
    cache.insert("too long to retain", &line, 500, allowed);
    assert!(!cache.lines.contains_key("too long to retain"));
}

#[test]
fn a_long_url_is_ignored_without_losing_the_word_after_it() {
    let (languages, _) = german_and_english();
    let text = format!("Hallo https://example.com/{} morgn", "a-b/".repeat(300));
    assert_eq!(words(&text, &languages.wrong(&text)), ["morgn"]);
}
