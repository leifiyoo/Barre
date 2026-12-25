//! Where the marks are in a text that is being written, so that the field can
//! show what `to_html` will make of it.

use std::ops::Range;

use super::{FORWARDED, emphasis, item, link, quote};

/// How a part of the text looks while it is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Bold,
    Italic,
    /// The label of a link.
    Link,
    /// A mark, or the address of a link. It stays, but steps back.
    Mark,
}

/// Byte ranges into `text`. The same lines count as in `to_html`.
pub fn shown(text: &str) -> Vec<(Range<usize>, Look)> {
    let mut all = Vec::new();
    let mut start = 0;
    for whole in text.split_inclusive('\n') {
        let line = whole.trim_end_matches(['\n', '\r']);
        if line.trim() == FORWARDED {
            break;
        }
        if quote(line).0 == 0 {
            let (body, at) = match item(line) {
                Some(body) => (body, start + line.len() - body.len()),
                None => (line, start),
            };
            inline(body, at, &mut all);
        }
        start += whole.len();
    }
    all
}

/// `at` is where `line` starts in the whole text.
fn inline(line: &str, at: usize, all: &mut Vec<(Range<usize>, Look)>) {
    let mut rest = line;
    let mut before = None;
    while let Some(c) = rest.chars().next() {
        let place = at + line.len() - rest.len();
        if let Some((tag, inner, after)) = emphasis(rest, before) {
            let (look, width) = match tag {
                "strong" => (Look::Bold, 2),
                _ => (Look::Italic, 1),
            };
            let start = place + width;
            let end = start + inner.len();
            all.push((place..start, Look::Mark));
            all.push((start..end, look));
            all.push((end..end + width, Look::Mark));
            inline(inner, start, all);
            (rest, before) = (after, Some('*'));
        } else if let Some((label, _, after)) = link(rest) {
            let start = place + 1;
            let end = start + label.len();
            all.push((place..start, Look::Mark));
            all.push((start..end, Look::Link));
            all.push((end..at + line.len() - after.len(), Look::Mark));
            (rest, before) = (after, Some(')'));
        } else {
            rest = rest.strip_prefix(c).unwrap_or_default();
            before = Some(c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(text: &str) -> Vec<(&str, Look)> {
        let all = shown(text).into_iter();
        all.map(|(range, look)| (text.get(range).unwrap_or_default(), look))
            .collect()
    }

    #[test]
    fn the_marked_words_are_found() {
        assert_eq!(
            parts("Ä\n• **zehn** ok"),
            [("**", Look::Mark), ("zehn", Look::Bold), ("**", Look::Mark)]
        );
        assert_eq!(
            parts("- [map](https://x.example)."),
            [
                ("[", Look::Mark),
                ("map", Look::Link),
                ("](https://x.example)", Look::Mark)
            ]
        );
    }

    #[test]
    fn what_is_not_formatted_is_not_shown_so() {
        for text in ["2*3*4", "> *quoted*", "Forwarded message\n*theirs*"] {
            assert_eq!(parts(text), [], "{text}");
        }
    }
}
