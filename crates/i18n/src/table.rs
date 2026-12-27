//! The words of one language: one line for each English text, with a tab
//! between the two.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::OnceLock;

use crate::Language;

pub(crate) type Table = HashMap<Cow<'static, str>, Cow<'static, str>>;

/// The file of a language. English needs none, its texts are the keys.
pub(crate) fn file(language: Language) -> &'static str {
    use Language::*;
    match language {
        English => include_str!("../locales/en.tsv"),
        German => include_str!("../locales/de.tsv"),
        Spanish => include_str!("../locales/es.tsv"),
        French => include_str!("../locales/fr.tsv"),
        Italian => include_str!("../locales/it.tsv"),
        Portuguese => include_str!("../locales/pt.tsv"),
        Dutch => include_str!("../locales/nl.tsv"),
        Polish => include_str!("../locales/pl.tsv"),
        Swedish => include_str!("../locales/sv.tsv"),
        Turkish => include_str!("../locales/tr.tsv"),
        Russian => include_str!("../locales/ru.tsv"),
        Ukrainian => include_str!("../locales/uk.tsv"),
        Hindi => include_str!("../locales/hi.tsv"),
        Indonesian => include_str!("../locales/id.tsv"),
        Japanese => include_str!("../locales/ja.tsv"),
        Korean => include_str!("../locales/ko.tsv"),
        ChineseSimplified => include_str!("../locales/zh-Hans.tsv"),
        ChineseTraditional => include_str!("../locales/zh-Hant.tsv"),
    }
}

/// `\n` and `\t` stand for a new line and a tab, so that a text stays one line.
pub(crate) fn unescape(text: &'static str) -> Cow<'static, str> {
    if !text.contains('\\') {
        return Cow::Borrowed(text);
    }
    Cow::Owned(text.replace("\\n", "\n").replace("\\t", "\t"))
}

pub(crate) fn parse(file: &'static str) -> Table {
    file.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(english, other)| (unescape(english), unescape(other)))
        .collect()
}

/// Read once, when the language is first used.
pub(crate) fn of(language: Language) -> &'static Table {
    static TABLES: [OnceLock<Table>; Language::ALL.len()] =
        [const { OnceLock::new() }; Language::ALL.len()];
    TABLES[language as usize].get_or_init(|| parse(file(language)))
}
