//! Small helpers for text from strangers.

use crate::{Block, Span};

/// Longer header texts are cut. No honest subject or name comes close.
const LONGEST_LINE: usize = 1_000;

/// Stands at the end of a mail that was cut.
pub fn cut_note() -> Block {
    let note = Span::plain("The rest of this message is too long to show.");
    Block::Paragraph(vec![note])
}

/// One line without control characters, so that a header value cannot start a
/// new line anywhere later, and without those that turn text around.
pub fn one_line(text: &str) -> String {
    let mut line = String::new();
    let mut left = LONGEST_LINE;
    let mut gap = false;
    for c in text.chars() {
        if c.is_control() || c.is_whitespace() {
            gap = !line.is_empty();
            continue;
        }
        if is_invisible(c) {
            continue;
        }
        if gap && left > 0 {
            line.push(' ');
            left -= 1;
        }
        if left == 0 {
            line.push('…');
            break;
        }
        line.push(c);
        left -= 1;
        gap = false;
    }
    line
}

/// One paragraph while it is collected.
#[derive(Debug, Default)]
pub struct Line {
    spans: Vec<Span>,
}

impl Line {
    /// Adds text and folds white space, as a browser does. `look` is a span
    /// without text.
    pub fn push(&mut self, text: &str, look: &Span) {
        let mut folded = String::new();
        let mut after_space = self.last().is_none_or(is_space);
        for c in text.chars().filter(|c| !is_invisible(*c)) {
            let c = if is_space(c) { ' ' } else { c };
            if c != ' ' || !after_space {
                folded.push(c);
            }
            after_space = c == ' ';
        }
        self.add(&folded, look);
    }

    /// Adds text as it is.
    pub fn push_exact(&mut self, text: &str, look: &Span) {
        let clean: String = text
            .chars()
            .filter(|c| matches!(c, '\n' | '\t') || !is_invisible(*c))
            .collect();
        self.add(&clean, look);
    }

    pub fn push_break(&mut self) {
        if let Some(last) = self.spans.last_mut() {
            last.text.truncate(last.text.trim_end_matches(' ').len());
            last.text.push('\n');
        }
    }

    pub fn ends_with_break(&self) -> bool {
        self.last() == Some('\n')
    }

    fn last(&self) -> Option<char> {
        self.spans.last().and_then(|span| span.text.chars().last())
    }

    fn add(&mut self, text: &str, look: &Span) {
        if text.is_empty() {
            return;
        }
        if let Some(last) = self.spans.last_mut() {
            let same = Span {
                text: std::mem::take(&mut last.text),
                ..look.clone()
            };
            let fits = last.clone()
                == Span {
                    text: String::new(),
                    ..look.clone()
                };
            last.text = same.text;
            if fits {
                last.text.push_str(text);
                return;
            }
        }
        self.spans.push(Span {
            text: text.to_owned(),
            ..look.clone()
        });
    }

    /// The spans without white space at both ends. Nothing if there is no text.
    pub fn into_spans(mut self) -> Vec<Span> {
        while let Some(last) = self.spans.last_mut() {
            last.text.truncate(last.text.trim_end().len());
            if !last.text.is_empty() {
                break;
            }
            self.spans.pop();
        }
        let blank = |span: &Span| span.text.trim_start().is_empty();
        let start = self.spans.iter().take_while(|span| blank(span)).count();
        self.spans.drain(..start);
        if let Some(first) = self.spans.first_mut() {
            first.text = first.text.trim_start().to_owned();
        }
        self.spans
    }

    pub fn into_text(self) -> String {
        self.spans.into_iter().map(|span| span.text).collect()
    }
}

fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\u{000C}')
}

/// Control characters, and characters that turn text around or fill space
/// without being seen. A right-to-left mark is kept: Hebrew and Arabic need it.
pub fn is_invisible(c: char) -> bool {
    c.is_control() && !is_space(c)
        || matches!(
            c,
            '\u{00AD}' | '\u{034F}' | '\u{200B}' | '\u{202A}'..='\u{202E}'
                | '\u{2060}'..='\u{2069}' | '\u{FEFF}'
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_stays_one_line_and_short() {
        assert_eq!(one_line(" a\r\n\tb\0c  "), "a b c");
        assert_eq!(one_line(&"ü".repeat(5_000)).chars().count(), 1_001);
        let full = "界".repeat(LONGEST_LINE);
        assert_eq!(one_line(&format!("{full}  ")), full);
        assert_eq!(one_line(&format!("{full}  z")), format!("{full}…"));
        // Text that is turned around would show another address.
        assert_eq!(one_line("a\u{202E}b\u{2066}c \u{2069} d\u{200B}"), "abc d");
    }
}
