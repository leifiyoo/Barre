//! `NSSpellChecker`, the spell checker of macOS with the words of the user.

use std::ops::Range;

use objc2_app_kit::NSSpellChecker;
use objc2_foundation::{NSRange, NSString};

use super::SUGGESTIONS;
use crate::utf16::byte_ranges;

/// The languages that are offered beside the one of the user.
const OTHERS: [&str; 2] = ["de", "en"];

/// One language, such as `de` or `en_GB`.
pub struct Speller(String);

/// The language of the user first, then German and English.
pub fn spellers() -> Vec<Speller> {
    let checker = NSSpellChecker::sharedSpellChecker();
    let known: Vec<String> = checker
        .availableLanguages()
        .iter()
        .map(|tag| tag.to_string())
        .collect();
    let mut tags = vec![checker.language().to_string()];
    for other in OTHERS {
        if tags.iter().all(|tag| primary(tag) != other) {
            let found = known.iter().find(|tag| primary(tag) == other);
            tags.extend(found.cloned());
        }
    }
    tags.into_iter().map(Speller).collect()
}

fn primary(tag: &str) -> &str {
    tag.split(['_', '-']).next().unwrap_or_default()
}

impl Speller {
    /// Such as `en` or `de`.
    pub fn language(&self) -> &str {
        primary(&self.0)
    }

    /// The byte ranges of the words in `text` that are not in the list.
    pub fn check(&self, text: &str) -> Vec<Range<usize>> {
        let checker = NSSpellChecker::sharedSpellChecker();
        let (words, language) = (NSString::from_str(text), NSString::from_str(&self.0));
        let length = words.length();
        let mut found = Vec::new();
        let mut from = 0;
        while from < length {
            // SAFETY: the pointer for the number of words may be null.
            let wrong = unsafe {
                checker
                    .checkSpellingOfString_startingAt_language_wrap_inSpellDocumentWithTag_wordCount(
                        &words,
                        from as isize,
                        Some(&language),
                        false,
                        0,
                        std::ptr::null_mut(),
                    )
            };
            // Nothing found has no length.
            if wrong.length == 0 || wrong.location < from {
                break;
            }
            found.push((wrong.location, wrong.length));
            from = wrong.location + wrong.length;
        }
        byte_ranges(text, &found)
    }

    /// What `word` may have been meant to be, best first.
    pub fn suggest(&self, word: &str) -> Vec<String> {
        let checker = NSSpellChecker::sharedSpellChecker();
        let (text, language) = (NSString::from_str(word), NSString::from_str(&self.0));
        let all = NSRange::new(0, text.length());
        let guesses = checker.guessesForWordRange_inString_language_inSpellDocumentWithTag(
            all,
            &text,
            Some(&language),
            0,
        );
        let guesses = guesses.iter().flat_map(|list| list.iter());
        guesses
            .take(SUGGESTIONS)
            .map(|guess| guess.to_string())
            .collect()
    }

    /// Adds `word` to the dictionary of the user in macOS.
    pub fn add(&self, word: &str) {
        NSSpellChecker::sharedSpellChecker().learnWord(&NSString::from_str(word));
    }
}
