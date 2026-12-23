//! Mail without HTML.

use crate::autolink::with_links;
use crate::text::cut_note;
use crate::{Block, ImageRef};

/// How the lines of a plain text belong together (RFC 3676).
#[derive(Debug, Clone, Copy, Default)]
pub struct Flow {
    /// A space at the end of a line means that the next one continues it.
    pub flowed: bool,
    /// And that space is not part of the text.
    pub drop_space: bool,
}

/// Longer texts and more paragraphs only slow the window down.
const MOST_TEXT: usize = 2 * 1024 * 1024;
const MOST_PARAGRAPHS: usize = 20_000;
const MOST_LINKS: usize = 20_000;
/// Deeper quotes are drawn on the last level.
const DEEPEST_QUOTE: usize = 16;

pub fn to_blocks(text: &str, flow: Flow, strip_tracking: bool) -> Vec<Block> {
    let end = text.floor_char_boundary(MOST_TEXT);
    let mut cut = end < text.len();
    let mut quotes = Quotes::default();
    let mut paragraph = String::new();
    let mut depth = 0;
    let mut paragraphs = 0;
    let mut links = MOST_LINKS;
    let mut joined = false;
    for line in text.get(..end).unwrap_or(text).lines() {
        let (level, line) = split_quote(line, flow.flowed);
        if level != depth || line.trim().is_empty() {
            let spans = with_links(&paragraph, strip_tracking, &mut links);
            if !spans.is_empty() {
                quotes.push(depth, Block::Paragraph(spans));
                paragraphs += 1;
            }
            paragraph.clear();
            depth = level;
        }
        if paragraphs == MOST_PARAGRAPHS {
            cut = true;
            break;
        }
        if !paragraph.is_empty() && !joined {
            paragraph.push('\n');
        }
        joined = flow.flowed && line.ends_with(' ') && line != "-- ";
        paragraph.push_str(match joined {
            true if flow.drop_space => line.strip_suffix(' ').unwrap_or(line),
            true => line,
            false => line.trim_end(),
        });
    }
    let spans = with_links(&paragraph, strip_tracking, &mut links);
    if !spans.is_empty() {
        quotes.push(depth, Block::Paragraph(spans));
    }
    let mut blocks = quotes.finish();
    if cut {
        blocks.push(cut_note());
    }
    blocks
}

/// The number of `>` in front of a line, and the line without them.
fn split_quote(line: &str, stuffed: bool) -> (usize, &str) {
    let mut rest = line;
    let mut depth = 0;
    while let Some(inner) = rest.strip_prefix('>').or_else(|| match depth {
        0 => None,
        _ => rest.strip_prefix(" >"),
    }) {
        depth += 1;
        rest = inner;
    }
    if depth > 0 || stuffed {
        rest = rest.strip_prefix(' ').unwrap_or(rest);
    }
    (depth.min(DEEPEST_QUOTE), rest)
}

/// Puts paragraphs into quotes of the right depth.
#[derive(Default)]
struct Quotes {
    done: Vec<Block>,
    open: Vec<Vec<Block>>,
}

impl Quotes {
    fn push(&mut self, depth: usize, block: Block) {
        self.go_to(depth);
        self.open.last_mut().unwrap_or(&mut self.done).push(block);
    }

    fn go_to(&mut self, depth: usize) {
        self.open.resize_with(self.open.len().max(depth), Vec::new);
        while self.open.len() > depth
            && let Some(inner) = self.open.pop()
        {
            let outer = self.open.last_mut().unwrap_or(&mut self.done);
            outer.push(Block::Quote(inner));
        }
    }

    fn finish(mut self) -> Vec<Block> {
        self.go_to(0);
        self.done
    }
}

/// The words of a mail that has only HTML.
pub fn from_blocks(blocks: &[Block]) -> String {
    let parts = blocks.iter().map(|block| match block {
        Block::Paragraph(spans) | Block::Heading(_, spans) => {
            spans.iter().map(|span| span.text.as_str()).collect()
        }
        Block::List { ordered, items } => {
            let items = items.iter().enumerate().map(|(place, item)| {
                let mark = match ordered {
                    true => format!("{}. ", place + 1),
                    false => "- ".to_owned(),
                };
                mark + &from_blocks(item).replace('\n', "\n  ")
            });
            items.collect::<Vec<_>>().join("\n")
        }
        Block::Quote(inner) => {
            let inner = from_blocks(inner);
            let lines = inner.lines().map(|line| match line {
                "" => ">".to_owned(),
                line => format!("> {line}"),
            });
            lines.collect::<Vec<_>>().join("\n")
        }
        Block::Code(text) => text.clone(),
        Block::Image(ImageRef::Remote { alt, .. }) => alt.clone(),
        Block::Table(rows) => {
            let rows = rows.iter().map(|row| {
                let cells = row.iter().map(|cell| from_blocks(cell));
                cells.collect::<Vec<_>>().join("\t")
            });
            rows.collect::<Vec<_>>().join("\n")
        }
        Block::Image(ImageRef::Inline { .. }) | Block::Rule => String::new(),
    });
    let parts: Vec<String> = parts.filter(|part| !part.is_empty()).collect();
    parts.join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Span;

    fn plain(text: &str) -> Vec<Block> {
        to_blocks(text, Flow::default(), true)
    }

    fn text(text: &str) -> Block {
        Block::Paragraph(vec![Span::plain(text)])
    }

    #[test]
    fn lines_and_quotes_are_kept() {
        let mail =
            "Hi Mia,\r\n  two lines\r\n\r\n\r\n> one\r\n>> two\r\n> > three\r\n>\r\n> four\r\nBye";
        let inner = Block::Quote(vec![text("two\nthree")]);
        let quote = Block::Quote(vec![text("one"), inner, text("four")]);
        assert_eq!(
            plain(mail),
            [text("Hi Mia,\n  two lines"), quote, text("Bye")]
        );
        assert_eq!(plain(" \r\n\r\n"), []);
        assert_eq!(plain("a\u{202E}b\u{7}"), [text("ab")]);
    }

    #[test]
    fn flowed_lines_are_joined() {
        let mail = "This is \r\none line.\r\n From here\r\n> a \r\n> b\r\n-- \r\nMia";
        let flowed = Flow {
            flowed: true,
            drop_space: false,
        };
        let quote = Block::Quote(vec![text("a b")]);
        let expected = [text("This is one line.\nFrom here"), quote, text("--\nMia")];
        assert_eq!(to_blocks(mail, flowed, true), expected);
        let dropped = Flow {
            flowed: true,
            drop_space: true,
        };
        assert_eq!(to_blocks("ab \r\ncd", dropped, true), [text("abcd")]);
    }

    #[test]
    fn addresses_become_links() {
        let found = |mail: &str| -> Vec<(String, Option<String>)> {
            let Some(Block::Paragraph(spans)) = plain(mail).pop() else {
                panic!("no paragraph");
            };
            let pair = |span: Span| (span.text, span.link.map(|link| link.url));
            spans.into_iter().map(pair).collect()
        };
        let link = |text: &str, url: &str| (text.to_owned(), Some(url.to_owned()));
        let rest = |text: &str| (text.to_owned(), None);
        assert_eq!(
            found("See (https://a.example/x?utm_source=1&b=2), or www.b.example."),
            [
                rest("See ("),
                link(
                    "https://a.example/x?utm_source=1&b=2",
                    "https://a.example/x?b=2"
                ),
                rest("), or "),
                link("www.b.example", "https://www.b.example/"),
                rest("."),
            ]
        );
        assert_eq!(
            found("<https://a.example/f_(x)> mia@b.example!"),
            [
                rest("<"),
                link("https://a.example/f_(x)", "https://a.example/f_(x)"),
                rest("> "),
                link("mia@b.example", "mailto:mia@b.example"),
                rest("!"),
            ]
        );
        for none in [
            "javascript:alert(1)",
            "file:///c:/x",
            "a@b",
            "@",
            "https://",
            "www.",
        ] {
            assert_eq!(found(none), [rest(none)], "{none}");
        }
    }

    #[test]
    fn a_hostile_text_ends_at_a_limit() {
        for mail in [
            ">".repeat(1_000_000),
            "> \n\n>> x\n".repeat(200_000),
            "a\n\n".repeat(500_000),
        ] {
            let found = plain(&mail);
            assert!(found.len() <= 20_001);
        }
        let end = plain(&"a\n\n".repeat(50_000)).pop();
        assert_eq!(
            end,
            Some(text("The rest of this message is too long to show."))
        );
    }

    /// Looking for the end of an address must not take quadratic time.
    #[test]
    fn a_long_word_is_read_once() {
        let word = format!("a{}", ")".repeat(300_000));
        assert_eq!(plain(&word), [text(&word)]);
        let many = format!("https://a.example/{} ", ")".repeat(8_000)).repeat(200);
        assert_eq!(plain(&many).len(), 1);
    }

    #[test]
    fn blocks_become_text_again() {
        let list = Block::List {
            ordered: true,
            items: vec![vec![text("a")], vec![text("b")]],
        };
        let cell = |cell: &str| vec![text(cell)];
        let blocks = [
            Block::Heading(1, vec![Span::plain("Hello")]),
            list,
            Block::Quote(vec![text("q\nr"), text("s")]),
            Block::Table(vec![vec![cell("Tea"), cell("4 €")]]),
            Block::Image(ImageRef::Remote {
                url: "https://a.example".into(),
                alt: "Photo".into(),
            }),
            Block::Rule,
            Block::Code("x".into()),
        ];
        let expected = "Hello\n\n1. a\n2. b\n\n> q\n> r\n>\n> s\n\nTea\t4 €\n\nPhoto\n\nx";
        assert_eq!(from_blocks(&blocks), expected);
    }
}
