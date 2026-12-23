//! Cleaned HTML as a flat list of tags and texts.

use std::cell::RefCell;

use html5ever::tendril::StrTendril;
use html5ever::tokenizer::{
    BufferQueue, Tag, TagKind, Token, TokenSink, TokenSinkResult, Tokenizer,
};

#[derive(Debug)]
pub enum Piece {
    Open(Tag),
    /// The cleaned HTML is well nested, so this always ends the last open tag.
    Close,
    /// A tag that never has anything in it.
    Single(Tag),
    Text(StrTendril),
}

pub struct Pieces {
    pub list: Vec<Piece>,
    /// There was more than anyone would read.
    pub cut: bool,
}

/// Enough for the longest newsletters. More would only slow the window down.
const MOST_TAGS: usize = 20_000;
const MOST_TEXT: usize = 2 * 1024 * 1024;

#[derive(Default)]
struct Collected {
    list: Vec<Piece>,
    tags: usize,
    text: usize,
    cut: bool,
}

#[derive(Default)]
struct Collector(RefCell<Collected>);

impl TokenSink for Collector {
    type Handle = ();

    fn process_token(&self, token: Token, _: u64) -> TokenSinkResult<()> {
        let mut all = self.0.borrow_mut();
        if all.cut {
            return TokenSinkResult::Continue;
        }
        match token {
            Token::TagToken(tag) => {
                let piece = match tag.kind {
                    TagKind::EndTag => Piece::Close,
                    TagKind::StartTag if is_single(&tag) => Piece::Single(tag),
                    TagKind::StartTag => Piece::Open(tag),
                };
                all.tags += usize::from(!matches!(piece, Piece::Close));
                all.list.push(piece);
            }
            Token::CharacterTokens(text) => {
                all.text += text.len();
                if all.text <= MOST_TEXT {
                    all.list.push(Piece::Text(text));
                }
            }
            _ => {}
        }
        all.cut = all.tags > MOST_TAGS || all.text > MOST_TEXT;
        TokenSinkResult::Continue
    }
}

fn is_single(tag: &Tag) -> bool {
    matches!(&*tag.name, "br" | "hr" | "img")
}

pub fn split(html: &str) -> Pieces {
    let tokenizer = Tokenizer::new(Collector::default(), Default::default());
    let input = BufferQueue::default();
    // In portions, so that one long text cannot step over the limit at once.
    let mut rest = html;
    while !rest.is_empty() && !tokenizer.sink.0.borrow().cut {
        let end = rest.floor_char_boundary(64 * 1024);
        let (portion, after) = rest.split_at_checked(end).unwrap_or((rest, ""));
        input.push_back(portion.into());
        let _ = tokenizer.feed(&input);
        rest = after;
    }
    // Hands over what it still holds back, such as a last `&gt;`.
    tokenizer.end();
    let all = tokenizer.sink.0.take();
    Pieces {
        list: all.list,
        cut: all.cut,
    }
}

/// The value of an attribute, or nothing.
pub fn attribute<'a>(tag: &'a Tag, name: &str) -> Option<&'a str> {
    let mut all = tag.attrs.iter();
    all.find(|one| &*one.name.local == name)
        .map(|one| &*one.value)
}

pub fn is_block(name: &str) -> bool {
    !matches!(
        name,
        "a" | "b"
            | "big"
            | "cite"
            | "code"
            | "del"
            | "em"
            | "font"
            | "i"
            | "ins"
            | "kbd"
            | "s"
            | "samp"
            | "small"
            | "span"
            | "strike"
            | "strong"
            | "sub"
            | "sup"
            | "tt"
            | "u"
    )
}
