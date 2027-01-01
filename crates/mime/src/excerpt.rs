//! How a mail starts, for the list and for notifications.
//!
//! The plain text that senders put beside their HTML is often made by a machine:
//! it holds style sheets, the HTML itself, long rules of dashes and addresses of
//! pictures. So this goes by what the reader shows, and drops what nobody reads.

use crate::text::is_invisible;
use crate::{Block, HtmlOptions, Span, fresh, html};

/// Enough to fill a line and a notification.
const MOST_LETTERS: usize = 300;
/// The start of a mail is within this much of it.
const MOST_READ: usize = 100_000;
/// A shorter run of signs such as `---` can be part of a sentence.
const RULE: usize = 4;

/// The first readable words of a mail on one line. Empty if it has none.
pub fn excerpt(body: &[Block], text: &str) -> String {
    let mut shown = String::new();
    collect(body, "", &mut shown);
    // Sent as plain text, but it is HTML.
    if is_source(&shown) {
        let blocks = html::to_blocks(&shown, &HtmlOptions::default());
        shown.clear();
        collect(&blocks, "", &mut shown);
    }
    let found = readable(&shown);
    match found.is_empty() {
        // A mail of pictures alone.
        true if !is_source(text) => {
            let end = text.floor_char_boundary(MOST_READ);
            readable(text.get(..end).unwrap_or(text))
        }
        _ => found,
    }
}

/// The text of the blocks. Quotes are marked, so that they can be left out.
/// Pictures say nothing about how a mail starts.
fn collect(blocks: &[Block], mark: &str, into: &mut String) {
    for block in blocks {
        if into.len() >= MOST_READ {
            return;
        }
        match block {
            Block::Paragraph(spans) | Block::Heading(_, spans) => {
                // A link around a picture stands there alone, as its host.
                let host = |span: &Span| span.link.as_ref().is_some_and(|l| l.host == span.text);
                if !matches!(spans.as_slice(), [one] if host(one)) {
                    let text: String = spans.iter().map(|span| span.text.as_str()).collect();
                    add(&text, mark, into);
                }
            }
            Block::Code(text) => add(text, mark, into),
            Block::List { items, .. } => {
                items.iter().for_each(|item| collect(item, mark, into));
            }
            Block::Quote(inner) => collect(inner, "> ", into),
            Block::Table(rows) => {
                let cells = rows.iter().flatten();
                cells.for_each(|cell| collect(cell, mark, into));
            }
            Block::Image(_) | Block::Rule => {}
        }
    }
}

fn add(text: &str, mark: &str, into: &mut String) {
    let end = text.floor_char_boundary(MOST_READ);
    for line in text.get(..end).unwrap_or(text).lines() {
        into.push_str(mark);
        into.push_str(line);
        into.push('\n');
    }
    into.push('\n');
}

fn is_source(text: &str) -> bool {
    let start = text.trim_start().as_bytes();
    let starts = |with: &[u8]| {
        let head = start.get(..with.len());
        head.is_some_and(|head| head.eq_ignore_ascii_case(with))
    };
    starts(b"<!doctype html") || starts(b"<html")
}

fn readable(text: &str) -> String {
    let new = without_styles(&fresh::new_text(text));
    let mut line = String::new();
    let mut letters = 0;
    for source in new.lines() {
        for word in words_of(source) {
            if !line.is_empty() {
                // A separator without the next letter would be a trailing space.
                if letters + 1 >= MOST_LETTERS {
                    return line;
                }
                line.push(' ');
                letters += 1;
            }
            for c in word.chars() {
                if letters == MOST_LETTERS {
                    return line;
                }
                line.push(c);
                letters += 1;
            }
        }
    }
    line
}

/// The words of one line without addresses and drawn rules.
fn words_of(line: &str) -> Vec<&str> {
    let mut words = Vec::new();
    let mut removed = false;
    let mut in_picture = false;
    for word in line.split_whitespace() {
        // Some programs write `[image: Logo]` where a picture was.
        in_picture |= word.starts_with("[image:") || word.starts_with("[cid:");
        if in_picture {
            in_picture = !word.contains(']');
            continue;
        }
        let word = match address_at(word) {
            Some(at) => {
                removed = true;
                let before = word.get(..at).unwrap_or_default();
                before.trim_end_matches(['(', '<', '[', ']', '"', '\''])
            }
            None => word,
        };
        // Newsletters fill their preview with letters that cannot be seen.
        let blank = |c| is_invisible(c) || matches!(c, '\u{200C}' | '\u{200D}' | '\u{3164}');
        let word = without_rules(word.trim_matches(blank));
        if !word.is_empty() {
            words.push(word);
        }
    }
    // `View image: (https://…)` says nothing without its address.
    let label = words.last().is_some_and(|word| word.ends_with(':'));
    if removed && label && words.len() <= 4 {
        words.clear();
    }
    words
}

fn address_at(word: &str) -> Option<usize> {
    let lower = word.to_ascii_lowercase();
    let web = ["http://", "https://"].into_iter();
    let found = web.filter_map(|start| lower.find(start)).min();
    let bare = lower.trim_start_matches(['(', '<', '[', '"', '\'']);
    found.or_else(|| {
        let www = bare.starts_with("www.") && bare.len() > 4;
        www.then(|| lower.len() - bare.len())
    })
}

/// `word` without a drawn rule at its start or end.
fn without_rules(word: &str) -> &str {
    let drawn = |c: char| "-=_*~#•·─━═+|.".contains(c);
    let mut rest = word;
    // Three dots are no rule, and `#hashtag` is a word.
    let head = rest.len() - rest.trim_start_matches(drawn).len();
    if rest.chars().take_while(|c| drawn(*c)).count() >= RULE {
        rest = rest.get(head..).unwrap_or_default();
    }
    let kept = rest.trim_end_matches(drawn);
    let tail = rest.get(kept.len()..).unwrap_or_default();
    match tail.chars().count() >= RULE {
        true => kept,
        false => rest,
    }
}

/// `text` without the rules of a style sheet, such as `body { margin: 0 }`.
/// Braces that hold something else stay.
fn without_styles(text: &str) -> String {
    let mut kept = String::new();
    let mut depth = 0_usize;
    let mut open = 0;
    let mut done = 0;
    for (at, c) in text.char_indices() {
        match c {
            '{' => {
                if depth == 0 {
                    open = at;
                }
                depth += 1;
            }
            '}' if depth > 0 => {
                depth -= 1;
                if depth == 0 && is_style(text.get(open + 1..at).unwrap_or_default()) {
                    let before = text.get(done..open).unwrap_or_default();
                    kept.push_str(without_selector(before));
                    done = at + 1;
                }
            }
            _ => {}
        }
    }
    let rest = text.get(done..).unwrap_or_default();
    // A sheet that was cut off.
    let cut = depth > 0 && is_style(text.get(open + 1..).unwrap_or_default());
    match cut {
        true => kept.push_str(without_selector(text.get(done..open).unwrap_or_default())),
        false => kept.push_str(rest),
    }
    kept
}

/// Whether what stands between braces is `name: value` or more rules.
fn is_style(inside: &str) -> bool {
    let inside = inside.trim_start();
    let name = inside.split_once(':').map(|(name, _)| name.trim_end());
    let declaration = name.is_some_and(|name| {
        let letter = |c: char| c.is_ascii_alphabetic() || c == '-';
        !name.is_empty() && name.chars().all(letter)
    });
    let nested = inside.starts_with(['.', '#', '@']) && inside.contains('{');
    declaration || nested
}

/// `before` without the selector at its end, which can go over several lines.
fn without_selector(before: &str) -> &str {
    let mut end = before.trim_end().len();
    loop {
        let head = before.get(..end).unwrap_or_default();
        let start = head.rfind('\n').map_or(0, |at| at + 1);
        let above = before.get(..start).unwrap_or_default().trim_end();
        if !above.ends_with(',') {
            return before.get(..start).unwrap_or_default();
        }
        end = above.len();
    }
}

/// The excerpt of a mail that is only text, for tests.
#[cfg(test)]
fn of_text(text: &str) -> String {
    let flow = crate::plain::Flow::default();
    excerpt(&crate::plain::to_blocks(text, flow, true), text)
}

#[cfg(test)]
mod tests;
