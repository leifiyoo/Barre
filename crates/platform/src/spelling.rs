//! The spell checker of Windows. It runs in this process and reads only the
//! word lists on this computer.

use std::ops::Range;

use windows::Win32::Foundation::S_OK;
use windows::Win32::Globalization::{
    GetUserDefaultLocaleName, ISpellChecker, ISpellCheckerFactory, SpellCheckerFactory,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::core::{HSTRING, PWSTR};

/// More would fill the menu that shows them.
const SUGGESTIONS: usize = 5;

/// The variants that are tried, best first. Windows often has only one of them.
const GERMAN: [&str; 3] = ["de-DE", "de-AT", "de-CH"];
const ENGLISH: [&str; 5] = ["en-US", "en-GB", "en-AU", "en-CA", "en-IN"];

/// The word list of one language, and its tag such as `en-GB`.
pub struct Speller(ISpellChecker, String);

/// The language of the user first, then German and English, as far as Windows
/// has them in any variant. Empty if it has no spell checker or COM is not set up on this
/// thread.
pub fn spellers() -> Vec<Speller> {
    // SAFETY: the class and the interface belong together.
    let factory: windows::core::Result<ISpellCheckerFactory> =
        unsafe { CoCreateInstance(&SpellCheckerFactory, None, CLSCTX_INPROC_SERVER) };
    let Ok(factory) = factory else {
        return Vec::new();
    };
    let open = |tag: &str| {
        let tag = HSTRING::from(tag);
        // SAFETY: `tag` is a string that ends with zero.
        if !unsafe { factory.IsSupported(&tag) }.is_ok_and(|is| is.as_bool()) {
            return None;
        }
        // SAFETY: as above.
        let checker = unsafe { factory.CreateSpellChecker(&tag) };
        checker
            .ok()
            .map(|checker| Speller(checker, tag.to_string()))
    };
    languages(&user_language())
        .iter()
        .filter_map(|variants| variants.iter().find_map(|tag| open(tag)))
        .collect()
}

/// Such as `de-AT`. Empty if Windows does not say.
fn user_language() -> String {
    // The longest name that Windows gives, with the zero.
    let mut name = [0u16; 85];
    // SAFETY: `name` is valid for writing and holds its own length.
    let length = unsafe { GetUserDefaultLocaleName(&mut name) };
    let length = usize::try_from(length).unwrap_or(0).saturating_sub(1);
    String::from_utf16_lossy(name.get(..length).unwrap_or_default())
}

fn primary(tag: &str) -> &str {
    tag.split('-').next().unwrap_or_default()
}

/// One word list per language, so `de-AT` is not checked beside `de-DE`. Each
/// entry is one language with the tags to try.
fn languages(user: &str) -> Vec<Vec<&str>> {
    let mut languages: Vec<Vec<&str>> = Vec::new();
    for variants in [&[user][..], &GERMAN, &ENGLISH] {
        let Some(&first) = variants.first().filter(|tag| !tag.is_empty()) else {
            continue;
        };
        match languages.iter_mut().find(|one| {
            let tag = one.first().copied().unwrap_or_default();
            primary(tag) == primary(first)
        }) {
            Some(known) => known.extend(variants),
            None => languages.push(variants.to_vec()),
        }
    }
    languages
}

impl Speller {
    /// Such as `en` or `de`.
    pub fn language(&self) -> &str {
        primary(&self.1)
    }

    /// The byte ranges of the words in `text` that are not in the list.
    pub fn check(&self, text: &str) -> Vec<Range<usize>> {
        // SAFETY: the string ends with zero and lives through the call.
        let Ok(errors) = (unsafe { self.0.Check(&HSTRING::from(text)) }) else {
            return Vec::new();
        };
        let mut found = Vec::new();
        loop {
            let mut error = None;
            // SAFETY: `error` is valid for writing.
            if unsafe { errors.Next(&mut error) } != S_OK {
                break;
            }
            let Some(error) = error else { break };
            // SAFETY: both take nothing and only read the error.
            let (Ok(start), Ok(length)) =
                (unsafe { error.StartIndex() }, unsafe { error.Length() })
            else {
                continue;
            };
            found.push((start as usize, length as usize));
        }
        byte_ranges(text, &found)
    }

    /// What `word` may have been meant to be, best first.
    pub fn suggest(&self, word: &str) -> Vec<String> {
        // SAFETY: the string ends with zero and lives through the call.
        let Ok(words) = (unsafe { self.0.Suggest(&HSTRING::from(word)) }) else {
            return Vec::new();
        };
        let mut suggestions = Vec::new();
        while suggestions.len() < SUGGESTIONS {
            let mut one = [PWSTR::null()];
            // SAFETY: `one` is valid for writing one pointer.
            if unsafe { words.Next(&mut one, None) } != S_OK {
                break;
            }
            let [one] = one;
            if one.is_null() {
                break;
            }
            // SAFETY: Windows made a string that ends with zero.
            let read = unsafe { one.to_string() };
            // SAFETY: it is ours to free, and is not read afterwards.
            unsafe { CoTaskMemFree(Some(one.0.cast_const().cast())) };
            // For a word written twice Windows suggests the word itself.
            suggestions.extend(read.ok().filter(|suggestion| suggestion != word));
        }
        suggestions
    }

    /// Adds `word` to the dictionary of the user in Windows.
    pub fn add(&self, word: &str) {
        // A failure keeps the word underlined, which says enough.
        // SAFETY: the string ends with zero and lives through the call.
        let _ = unsafe { self.0.Add(&HSTRING::from(word)) };
    }
}

/// Windows counts in UTF-16, Rust in bytes. `found` is (start, length), in
/// order and without overlaps.
fn byte_ranges(text: &str, found: &[(usize, usize)]) -> Vec<Range<usize>> {
    let mut chars = text.char_indices();
    let (mut units, mut byte) = (0, 0);
    let mut byte_at = |unit: usize| {
        while units < unit {
            let Some((at, char)) = chars.next() else {
                break;
            };
            units += char.len_utf16();
            byte = at + char.len_utf8();
        }
        byte
    };
    found
        .iter()
        .map(|&(start, length)| byte_at(start)..byte_at(start.saturating_add(length)))
        .filter(|range| !range.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};

    use super::*;

    #[test]
    fn umlauts_and_emoji_keep_the_ranges_right() {
        // "Grüße 🎉 fehlr": 6 units for the first word and space, 2 for the emoji.
        let text = "Grüße 🎉 fehlr";
        let ranges = byte_ranges(text, &[(0, 5), (9, 5)]);
        let words: Vec<_> = ranges.iter().map(|range| text.get(range.clone())).collect();
        assert_eq!(words, [Some("Grüße"), Some("fehlr")]);
    }

    #[test]
    fn a_range_behind_the_end_is_no_word() {
        assert!(byte_ranges("ab", &[(5, 3)]).is_empty());
    }

    #[test]
    fn each_language_once_and_the_one_of_the_user_first() {
        let first = |user| {
            let all = languages(user).into_iter();
            all.map(|variants| variants[0]).collect::<Vec<_>>()
        };
        assert_eq!(first("de-AT"), ["de-AT", "en-US"]);
        assert_eq!(first("fr-FR"), ["fr-FR", "de-DE", "en-US"]);
        assert_eq!(first(""), ["de-DE", "en-US"]);
        // The other variants are still there if the own one is not.
        assert!(languages("de-AT")[0].contains(&"de-DE"));
        assert!(languages("")[1].contains(&"en-GB"));
    }

    #[test]
    fn windows_finds_a_typo_and_offers_the_word() {
        // SAFETY: it only sets up COM for this thread.
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        let spellers = spellers();
        let text = "a mistke";
        // A Windows without any of the languages has nothing to check.
        let Some(english) = spellers.iter().find(|one| !one.check(text).is_empty()) else {
            return;
        };
        assert_eq!(english.check(text), vec![2..8]);
        assert!(!english.suggest("mistke").is_empty());
    }
}
