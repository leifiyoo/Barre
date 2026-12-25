//! The quoted mail below an answer. In a conversation it is above already, so it
//! is folded.

use barre_core::mime::{Block, Span};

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
    (start > 0).then_some(start)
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
