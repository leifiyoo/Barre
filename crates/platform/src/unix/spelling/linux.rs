//! Reads the word lists that Linux keeps in `/usr/share/hunspell`, so it needs
//! a package such as `hunspell-de-de`. Words the user adds go into a file of
//! Barre.

mod words;

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Write;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::{env, fs};

use spellbook::Dictionary;

use super::SUGGESTIONS;

const FOLDERS: [&str; 2] = ["/usr/share/hunspell", "/usr/share/myspell"];

/// The variants that are tried, best first.
const GERMAN: [&str; 3] = ["de_DE", "de_AT", "de_CH"];
const ENGLISH: [&str; 5] = ["en_US", "en_GB", "en_AU", "en_CA", "en_IN"];

type List = Rc<RefCell<Dictionary>>;

thread_local! {
    /// Reading a list takes a moment, so each is read once. There are only as
    /// many as languages below.
    static READ: RefCell<HashMap<String, List>> = RefCell::default();
}

/// The word list of one language.
pub struct Speller {
    list: List,
    tag: String,
}

/// The language of the user first, then German and English, as far as they are
/// installed.
pub fn spellers() -> Vec<Speller> {
    let user = user_language();
    let mut spellers: Vec<Speller> = Vec::new();
    for variants in [&[user.as_str()][..], &GERMAN, &ENGLISH] {
        let Some(found) = variants.iter().find_map(|tag| open(tag)) else {
            continue;
        };
        if spellers
            .iter()
            .all(|one| one.language() != found.language())
        {
            spellers.push(found);
        }
    }
    spellers
}

/// Such as `de_AT`. Empty if the system does not say.
fn user_language() -> String {
    let set = ["LC_ALL", "LC_MESSAGES", "LANG"].into_iter();
    let set = set.filter_map(env::var_os).find(|value| !value.is_empty());
    let set = set
        .and_then(|value| value.into_string().ok())
        .unwrap_or_default();
    // `de_AT.UTF-8@euro` is `de_AT`.
    let tag = set.split(['.', '@']).next().unwrap_or_default();
    tag.to_owned()
}

fn open(tag: &str) -> Option<Speller> {
    // A tag is part of a file name, and the environment is not to choose a path.
    let plain = tag
        .chars()
        .all(|one| one.is_ascii_alphabetic() || one == '_');
    if tag.is_empty() || !plain {
        return None;
    }
    let list = READ.with_borrow_mut(|read| match read.get(tag) {
        Some(list) => Some(list.clone()),
        None => {
            let folder = FOLDERS.iter().map(Path::new);
            let list = folder.filter_map(|folder| load(folder, tag)).next()?;
            let list = Rc::new(RefCell::new(list));
            read.insert(tag.to_owned(), list.clone());
            Some(list)
        }
    })?;
    Some(Speller {
        list,
        tag: tag.to_owned(),
    })
}

fn load(folder: &Path, tag: &str) -> Option<Dictionary> {
    let text = |end: &str| {
        let bytes = fs::read(folder.join(format!("{tag}.{end}"))).ok()?;
        // Older lists are in Latin-1, where every byte is its own character.
        Some(
            String::from_utf8(bytes)
                .unwrap_or_else(|not| not.into_bytes().into_iter().map(char::from).collect()),
        )
    };
    let mut list = Dictionary::new(&text("aff")?, &text("dic")?).ok()?;
    let own = own_words().and_then(|file| fs::read_to_string(file).ok());
    for word in own.iter().flat_map(|words| words.lines()) {
        // A line that is no word stays out.
        let _ = list.add(word);
    }
    Some(list)
}

/// Beside the mail of Barre.
fn own_words() -> Option<PathBuf> {
    let set = env::var_os("XDG_DATA_HOME").map(PathBuf::from);
    let share = match set.filter(|path| path.is_absolute()) {
        Some(set) => set,
        None => PathBuf::from(env::var_os("HOME")?).join(".local/share"),
    };
    share.is_absolute().then(|| share.join("barre/words"))
}

impl Speller {
    /// Such as `en` or `de`.
    pub fn language(&self) -> &str {
        self.tag.split('_').next().unwrap_or_default()
    }

    /// The byte ranges of the words in `text` that are not in the list.
    pub fn check(&self, text: &str) -> Vec<Range<usize>> {
        let list = self.list.borrow();
        let mut words = words::in_text(text);
        words.retain(|range| {
            let word = text.get(range.clone()).unwrap_or_default();
            !list.check(word) && !list.check(&word.replace('’', "'"))
        });
        words
    }

    /// What `word` may have been meant to be, best first.
    pub fn suggest(&self, word: &str) -> Vec<String> {
        let mut found = Vec::new();
        self.list.borrow().suggest(word, &mut found);
        found.truncate(SUGGESTIONS);
        found
    }

    /// Adds `word` to the words of the user.
    pub fn add(&self, word: &str) {
        // A failure keeps the word underlined, which says enough.
        if self.list.borrow_mut().add(word).is_err() {
            return;
        }
        let Some(file) = own_words() else { return };
        let opened = fs::OpenOptions::new().create(true).append(true).open(file);
        if let Ok(mut opened) = opened {
            let _ = writeln!(opened, "{word}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typo_is_found_and_the_word_offered() {
        // A computer without the list has nothing to check.
        let Some(english) = open("en_US") else {
            return;
        };
        let text = "a mistke isn’t here, see https://exampel.org or bob@exampel.org";
        assert_eq!(english.check(text), vec![2..8]);
        assert!(english.suggest("mistke").contains(&"mistake".to_owned()));
        assert!(open("../../etc").is_none());
    }
}
