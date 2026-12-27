//! Messages that other parts of Barre made in English, such as errors.

use std::borrow::Cow;

use crate::{Language, current, table};

/// The message in the current language, if Barre knows it. A key with `{}`
/// matches what was filled in there, which is translated too where Barre knows
/// it, such as one error inside another. A translation that needs another order
/// writes `{0}`, `{1}`.
pub fn translate(message: &str) -> Cow<'_, str> {
    translate_to(current(), message)
}

pub(crate) fn translate_to(language: Language, message: &str) -> Cow<'_, str> {
    if language == Language::English {
        return Cow::Borrowed(message);
    }
    translate_within(language, message, 3)
}

fn translate_within(language: Language, message: &str, depth: u8) -> Cow<'_, str> {
    let table = table::of(language);
    if let Some(found) = table.get(message) {
        return Cow::Borrowed(found.as_ref());
    }
    if depth == 0 {
        return Cow::Borrowed(message);
    }
    // The template that says the most about the message wins.
    let best = table
        .iter()
        .filter(|(english, _)| english.contains("{}") && english.replace("{}", "").len() >= 4)
        .filter_map(|(english, other)| {
            let filled = captures(english, message)?;
            Some((english.len(), other, filled))
        })
        .max_by_key(|(length, ..)| *length);
    let Some((_, other, filled)) = best else {
        return Cow::Borrowed(message);
    };
    let filled: Vec<_> = filled
        .into_iter()
        .map(|part| translate_within(language, part, depth - 1))
        .collect();
    let mut out = String::new();
    let mut next = filled.iter();
    let mut rest = other.as_ref();
    while let Some((before, after)) = rest.split_once('{') {
        out.push_str(before);
        let numbered = after.split_once('}').and_then(|(name, behind)| {
            let part = match name {
                "" => next.next(),
                number => filled.get(number.parse::<usize>().ok()?),
            };
            Some((part?, behind))
        });
        match numbered {
            Some((part, behind)) => {
                out.push_str(part);
                rest = behind;
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    Cow::Owned(out)
}

/// What stands in `message` where `template` has `{}`.
fn captures<'a>(template: &str, message: &'a str) -> Option<Vec<&'a str>> {
    let mut pieces = template.split("{}");
    let head = pieces.next()?;
    let mut rest = message.strip_prefix(head)?;
    let mut pieces: Vec<&str> = pieces.collect();
    let tail = pieces.pop()?;
    rest = rest.strip_suffix(tail)?;
    let mut filled = Vec::new();
    for piece in pieces {
        // Two placeholders side by side cannot be told apart.
        if piece.is_empty() {
            return None;
        }
        let (part, behind) = rest.split_once(piece)?;
        filled.push(part);
        rest = behind;
    }
    filled.push(rest);
    Some(filled)
}
