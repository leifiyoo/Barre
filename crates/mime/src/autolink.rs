//! Finds web and mail addresses in plain text.

use std::ops::Range;

use crate::Span;
use crate::html::links;
use crate::text::Line;

/// The text as spans, with each address as a link. Each one takes 1 from `most`,
/// and the rest stays text.
pub fn with_links(text: &str, strip_tracking: bool, most: &mut usize) -> Vec<Span> {
    let mut line = Line::default();
    let normal = Span::default();
    for word in text.split_inclusive(char::is_whitespace) {
        let address = if *most > 0 { address_in(word) } else { None };
        let found = address.and_then(|(range, href)| {
            let shown = word.get(range.clone())?;
            let link = links::link(&href, shown, strip_tracking)?;
            let around = (word.get(..range.start)?, word.get(range.end..)?);
            Some((around, shown, link))
        });
        match found {
            Some(((before, after), shown, link)) => {
                *most -= 1;
                line.push_exact(before, &normal);
                let link = Span {
                    link: Some(link),
                    ..Span::default()
                };
                line.push_exact(shown, &link);
                line.push_exact(after, &normal);
            }
            None => line.push_exact(word, &normal),
        }
    }
    line.into_spans()
}

/// Where a word holds an address, and what it leads to.
fn address_in(word: &str) -> Option<(Range<usize>, String)> {
    if word.len() > links::LONGEST {
        return None;
    }
    let lower = word.to_ascii_lowercase();
    let web = ["https://", "http://"];
    let web = web.iter().filter_map(|scheme| lower.find(scheme)).min();
    let start = web.or_else(|| lower.find(|c: char| c.is_ascii_alphanumeric()))?;
    let rest = word.get(start..)?;
    let rest = rest.split(['<', '>', '"']).next()?;
    let shown = without_punctuation(rest);
    let href = if web.is_some() {
        shown.to_owned()
    } else if lower.get(start..)?.starts_with("www.") && shown.len() > 4 {
        format!("https://{shown}")
    } else {
        let (user, host) = shown.split_once('@')?;
        let odd = |c: char| matches!(c, '@' | '/' | ':' | '?' | '&' | '%');
        if user.is_empty() || !host.contains('.') || shown.replacen('@', "", 1).contains(odd) {
            return None;
        }
        format!("mailto:{shown}")
    };
    Some((start..start + shown.len(), href))
}

/// Punctuation behind an address belongs to the sentence. A closing bracket
/// belongs to the address if it was opened there.
fn without_punctuation(mut word: &str) -> &str {
    let open = word.matches('(').count();
    let mut closed = word.matches(')').count();
    while let Some(last) = word.chars().last() {
        match last {
            ')' if closed > open => closed -= 1,
            '.' | ',' | ';' | ':' | '!' | '?' | '\'' | ']' | '}' | '*' => {}
            _ if last.is_whitespace() => {}
            _ => break,
        }
        word = word.strip_suffix(last).unwrap_or_default();
    }
    word
}
