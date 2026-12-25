//! The quoted mail below an answer. In a conversation it is above already, so it
//! is folded.

use barre_core::mime::{Block, PageLine, Span};

use super::matches;

/// Where the trailing quote of a body starts. `None` if there is none, or if the
/// mail is nothing but quote. Answers written between quoted lines stay.
pub fn quoted_from(body: &[Block]) -> Option<usize> {
    let marked = body.iter().position(starts_original);
    let trailing = body
        .iter()
        .rposition(|block| !matches!(block, Block::Quote(_)))
        .map_or(0, |last| last + 1);
    let start = match marked {
        Some(marked) => marked,
        None if trailing < body.len() => {
            // "On Tuesday, Mia wrote:" belongs to the quote.
            let before = trailing.checked_sub(1).and_then(|at| body.get(at));
            trailing - usize::from(before.is_some_and(announces))
        }
        None => return None,
    };
    // A line drawn above the quote goes with it.
    let above = start.checked_sub(1).and_then(|at| body.get(at));
    let start = start - usize::from(matches!(above, Some(Block::Rule)));
    (start > 0).then_some(start)
}

/// Where on a drawn page the quote starts that `quoted_from` found: at the line
/// that announces it. `None` if nothing announces it or the page does not show
/// that line as one of its own. Then all of the page stays.
pub fn cut_at(body: &[Block], at: usize, lines: &[PageLine]) -> Option<f32> {
    let at = at + usize::from(matches!(body.get(at), Some(Block::Rule)));
    // Apple Mail writes the announcing line inside the quote.
    let head = match body.get(at)? {
        Block::Quote(inner) => inner.first()?,
        block => block,
    };
    if !announces(head) && !starts_original(head) {
        return None;
    }
    let Block::Paragraph(spans) = head else {
        return None;
    };
    let head = text(spans);
    let first = head.lines().next()?.trim();
    let mut found = matches::on_page(lines, first).into_iter();
    let line = found.find_map(|one| one.start.opens_line())?;
    // Something has to be left above.
    (line > 0).then(|| lines.get(line).map(|line| line.top))?
}

fn text(spans: &[Span]) -> String {
    spans.iter().map(|span| span.text.as_str()).collect()
}

fn announces(block: &Block) -> bool {
    let Block::Paragraph(spans) = block else {
        return false;
    };
    let text = text(spans);
    let text = text.trim_end();
    text.ends_with(':') && (text.contains("wrote") || text.contains("schrieb"))
}

/// The head that Outlook puts before the whole mail that it answers.
fn starts_original(block: &Block) -> bool {
    let Block::Paragraph(spans) = block else {
        return false;
    };
    let text = text(spans);
    let mut lines = text.lines().map(str::trim);
    let first = lines.next().unwrap_or_default();
    if first.starts_with("-----Original Message") || first.starts_with("-----Ursprüngliche") {
        return true;
    }
    let second = lines.next().unwrap_or_default();
    (first.starts_with("From:") && second.starts_with("Sent:"))
        || (first.starts_with("Von:") && second.starts_with("Gesendet:"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(text: &str) -> Block {
        Block::Paragraph(vec![Span {
            text: text.into(),
            ..Span::default()
        }])
    }

    fn line(text: &str, top: f32) -> PageLine {
        let letter = |c: char| barre_core::mime::PageLetter {
            bytes: c.len_utf8() as u16,
            left: 0.0,
            right: 1.0,
        };
        PageLine {
            text: text.into(),
            top,
            height: 20.0,
            letters: text.chars().map(letter).collect(),
            goes_on: false,
        }
    }

    #[test]
    fn a_page_is_cut_only_at_the_line_that_announces_the_quote() {
        let quote = Block::Quote(vec![said("Shall we?")]);
        let body = [said("Yes."), said("On Tue, Mia wrote:"), quote.clone()];
        let lines = [line("Yes.", 0.0), line("On Tue, Mia wrote:", 40.0)];
        assert_eq!(cut_at(&body, 1, &lines), Some(40.0));
        // Not on the page, or nothing above it.
        assert_eq!(cut_at(&body, 1, &lines[..1]), None);
        assert_eq!(cut_at(&body, 1, &lines[1..]), None);
        // Nothing says where the quote starts.
        assert_eq!(cut_at(&[said("Yes."), quote], 1, &lines), None);
        let inside = Block::Quote(vec![said("On Tue, Mia wrote:"), said("Shall we?")]);
        assert_eq!(cut_at(&[said("Yes."), inside], 1, &lines), Some(40.0));
    }

    #[test]
    fn only_the_quote_at_the_end_is_folded() {
        let quote = || Block::Quote(vec![said("Shall we?")]);
        let body = [said("Yes."), said("On Tue, Mia wrote:"), quote()];
        assert_eq!(quoted_from(&body), Some(1));
        let body = [said("Yes."), quote()];
        assert_eq!(quoted_from(&body), Some(1));
        // Answers between the quoted lines.
        let body = [quote(), said("Yes.")];
        assert_eq!(quoted_from(&body), None);
        // Nothing would be left.
        assert_eq!(quoted_from(&[quote()]), None);
        let head = said("From: Mia\nSent: Tuesday\nTo: Robin");
        assert_eq!(
            quoted_from(&[said("Yes."), head, said("Shall we?")]),
            Some(1)
        );
    }
}
