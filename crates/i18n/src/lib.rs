//! What Barre says, in the language of the user.
//!
//! The English text in the code is the key. A text without a translation shows
//! in English, and a test fails for it.

mod language;
mod message;
mod table;
#[cfg(test)]
mod tests;

use std::sync::atomic::{AtomicUsize, Ordering};

pub use language::Language;
pub use message::translate;

/// What the whole process speaks. The place in `Language::ALL`.
static CURRENT: AtomicUsize = AtomicUsize::new(0);

/// From now on. Whoever keeps a text has to ask for it again.
pub fn set(language: Language) {
    CURRENT.store(language as usize, Ordering::Relaxed);
}

/// What "System" means. English until the app asks the system, so that tests
/// read the same on every computer.
static SYSTEM: AtomicUsize = AtomicUsize::new(0);

/// Speaks the language of the system from now on.
pub fn follow_system() {
    let system = Language::of_system();
    SYSTEM.store(system as usize, Ordering::Relaxed);
    set(system);
}

/// The one the user picked, as the settings store it, else that of the system.
/// `true` if this changed the language.
pub fn choose(picked: &str) -> bool {
    let system = || at(SYSTEM.load(Ordering::Relaxed));
    let language = Language::of_locale(picked).unwrap_or_else(system);
    let changed = language != current();
    set(language);
    changed
}

pub fn current() -> Language {
    at(CURRENT.load(Ordering::Relaxed))
}

fn at(place: usize) -> Language {
    Language::ALL
        .get(place)
        .copied()
        .unwrap_or(Language::English)
}

/// The text in the current language.
pub fn t(english: &'static str) -> &'static str {
    in_language(current(), english)
}

fn in_language(language: Language, english: &'static str) -> &'static str {
    table::of(language)
        .get(english)
        .map_or(english, |found| found.as_ref())
}

/// Marks a text that is translated later with [`t`], such as one in a `const`.
/// The test that looks for texts without a translation finds it.
pub const fn key(english: &'static str) -> &'static str {
    english
}

/// The text with values put in, each where `{name}` stands. A translation may
/// order them as its language wants.
pub fn tf(english: &'static str, values: &[(&str, &str)]) -> String {
    fill(t(english), values)
}

/// The text for a counted thing. `{n}` is the number. A translation has the
/// forms of its language with `|` between them, under the English plural.
pub fn tn(count: usize, one: &'static str, many: &'static str) -> String {
    let count64 = u64::try_from(count).unwrap_or(u64::MAX);
    let language = current();
    let form = if language == Language::English {
        if count == 1 { one } else { many }
    } else {
        let forms = in_language(language, many);
        forms
            .split('|')
            .nth(language.plural(count64))
            .or_else(|| forms.split('|').next_back())
            .unwrap_or(many)
    };
    fill(form, &[("n", &count.to_string())])
}

/// One pass, so that a value with braces in it stays as it is.
fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some((before, after)) = rest.split_once('{') {
        out.push_str(before);
        let found = after.split_once('}').and_then(|(name, behind)| {
            let value = values.iter().find(|(known, _)| *known == name)?.1;
            Some((value, behind))
        });
        match found {
            Some((value, behind)) => {
                out.push_str(value);
                rest = behind;
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}
