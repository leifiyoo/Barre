//! Picks the body and the files out of the parts of a mail.

use std::collections::{HashMap, HashSet};

use mail_parser::{MessagePart, PartFlags, PartKind};

use crate::plain::{self, Flow};
use crate::text::{cut_note, one_line};
use crate::{
    Attachment, Block, HtmlOptions, ImageRef, ParseOptions, Risk, charset, html, name_risk,
    safe_file_name, to_blocks,
};

pub struct Content {
    pub body: Vec<Block>,
    pub text: String,
    pub page: Option<String>,
    pub attachments: Vec<Attachment>,
}

/// Together the parts of a body may have about this much text and links.
const MOST_BODY: usize = 3 * 1024 * 1024;
/// The body as plain text.
const MOST_TEXT: usize = 2 * 1024 * 1024;
const MOST_HTML_PARTS: usize = 20;

pub fn read(mail: &mail_parser::Message<'_>, options: &ParseOptions) -> Content {
    let from_html = HtmlOptions {
        strip_tracking: options.strip_tracking,
        parts: pictures(mail),
    };
    let mut body = Vec::new();
    let mut shown = HashSet::new();
    let mut pages = 0;
    let mut size = 0;
    // Such a part holds everything that was not taken apart any more.
    let unread = |part: &MessagePart<'_>| part.flags().contains(PartFlags::LIMIT_REACHED);
    let mut cut = mail.parts().any(|part| unread(&part));
    for part in mail.html_body().filter(|part| !unread(part)) {
        if size > MOST_BODY || pages == MOST_HTML_PARTS {
            cut = true;
            break;
        }
        let blocks = match (part.kind(), charset::text(&part)) {
            (PartKind::Html, Some(text)) => {
                pages += 1;
                let blocks = to_blocks(&text, &from_html);
                find_pictures(&blocks, &mut shown);
                blocks
            }
            (_, Some(text)) => plain::to_blocks(&text, flow(&part), options.strip_tracking),
            _ if is_picture(&part) => vec![Block::Image(ImageRef::Inline { part: part.id() })],
            _ => Vec::new(),
        };
        size += blocks.iter().map(weight).sum::<usize>();
        body.extend(blocks);
    }
    if body.is_empty() && !cut {
        // Some programs send an empty HTML part next to the real text.
        let parts = mail
            .text_body()
            .filter(|part| matches!(part.kind(), PartKind::Text));
        let texts = parts.filter_map(|part| Some((flow(&part), charset::text(&part)?)));
        let mut all =
            texts.map(|(flow, text)| plain::to_blocks(&text, flow, options.strip_tracking));
        body = all.find(|blocks| !blocks.is_empty()).unwrap_or_default();
    }
    let mut text = plain_text(mail).unwrap_or_else(|| plain::from_blocks(&body));
    text.truncate(text.floor_char_boundary(MOST_TEXT));
    if cut && body.last() != Some(&cut_note()) {
        body.push(cut_note());
    }
    // Pictures between two texts are part of the body, and files as well.
    let files = mail.attachments().chain(mail.html_body());
    let mut files: Vec<_> = files
        .filter(|part| !shown.contains(&part.id()))
        .filter(|part| !matches!(part.kind(), PartKind::Text | PartKind::Html) || is_file(part))
        .collect();
    files.sort_by_key(MessagePart::id);
    files.dedup_by_key(|part| part.id());
    Content {
        body,
        text,
        page: page(mail, &from_html),
        attachments: files.iter().map(describe).collect(),
    }
}

/// Some programs split a letter with pictures into many parts. Those are no
/// designs, so only a mail with a single one is drawn.
fn page(mail: &mail_parser::Message<'_>, options: &HtmlOptions) -> Option<String> {
    let mut parts = mail.html_body();
    let part = parts.next()?;
    if parts.next().is_some() || !matches!(part.kind(), PartKind::Html) {
        return None;
    }
    let bulk = mail.headers().all("List-Unsubscribe").next().is_some();
    html::page::read(&charset::text(&part)?, &options.parts, bulk)
}

/// The text that the sender wrote as an alternative to the HTML.
fn plain_text(mail: &mail_parser::Message<'_>) -> Option<String> {
    let mut texts = Vec::new();
    let mut size = 0;
    for part in mail.text_body().filter(MessagePart::is_text) {
        if matches!(part.kind(), PartKind::Html) {
            return None;
        }
        let text = charset::text(&part)?;
        texts.push(plain::from_blocks(&plain::to_blocks(
            &text,
            flow(&part),
            false,
        )));
        size += text.len();
        if size > MOST_TEXT {
            break;
        }
    }
    (!texts.is_empty()).then(|| texts.join("\n\n"))
}

/// Texts can be files too.
fn is_file(part: &MessagePart<'_>) -> bool {
    part.role() == mail_parser::PartRole::Attachment
}

fn flow(part: &MessagePart<'_>) -> Flow {
    let kind = part.content_type();
    let is = |name, wanted: &str| {
        let value = kind.as_ref().and_then(|kind| kind.attribute(name));
        value.is_some_and(|value| value.eq_ignore_ascii_case(wanted))
    };
    Flow {
        flowed: is("format", "flowed"),
        drop_space: is("delsp", "yes"),
    }
}

/// The pictures that HTML can name by their `Content-ID`.
fn pictures(mail: &mail_parser::Message<'_>) -> HashMap<String, u32> {
    let pictures = mail.parts().filter(is_picture);
    let named = pictures.filter_map(|part| Some((part.content_id()?.to_owned(), part.id())));
    named.collect()
}

fn is_picture(part: &MessagePart<'_>) -> bool {
    let kind = part.content_type();
    kind.is_some_and(|kind| kind.ctype().eq_ignore_ascii_case("image"))
}

fn find_pictures(blocks: &[Block], found: &mut HashSet<u32>) {
    for block in blocks {
        match block {
            Block::Image(ImageRef::Inline { part }) => {
                found.insert(*part);
            }
            Block::Quote(inner) => find_pictures(inner, found),
            Block::List { items, .. } => items.iter().for_each(|item| find_pictures(item, found)),
            Block::Table(rows) => {
                let cells = rows.iter().flatten();
                cells.for_each(|cell| find_pictures(cell, found));
            }
            _ => {}
        }
    }
}

/// About the memory that a block takes. Even an empty one costs something, and
/// a mail can have millions of them.
fn weight(block: &Block) -> usize {
    const EMPTY: usize = 64;
    let all = |blocks: &[Block]| EMPTY + blocks.iter().map(weight).sum::<usize>();
    let inner = match block {
        Block::Paragraph(spans) | Block::Heading(_, spans) => {
            let link = |span: &crate::Span| span.link.as_ref().map_or(0, |link| link.url.len());
            let span = |span| EMPTY + link(span) + span.text.len();
            spans.iter().map(span).sum()
        }
        Block::List { items, .. } => items.iter().map(|item| all(item)).sum(),
        Block::Quote(inner) => all(inner),
        Block::Code(text) => text.len(),
        Block::Image(ImageRef::Remote { url, alt }) => url.len() + alt.len(),
        Block::Table(rows) => rows.iter().flatten().map(|cell| all(cell)).sum(),
        Block::Image(_) | Block::Rule => 0,
    };
    EMPTY + inner
}

fn describe(part: &MessagePart<'_>) -> Attachment {
    let kind = part.content_type().map(|kind| {
        let sub = kind.subtype().unwrap_or("octet-stream");
        one_line(&format!("{}/{sub}", kind.ctype())).to_lowercase()
    });
    let mime = kind.unwrap_or_else(|| "application/octet-stream".into());
    let name = match part.attachment_name() {
        Some(name) => safe_file_name(name),
        None => format!("attachment{}", ending(&mime)),
    };
    // A program under the name of a document is no honest file.
    let program = part.decoded().starts_with(b"MZ");
    Attachment {
        part: part.id(),
        risk: if program {
            Risk::Executable
        } else {
            name_risk(&name)
        },
        name,
        mime,
        size: part.decoded_len() as u64,
    }
}

/// For files without a name.
fn ending(mime: &str) -> &'static str {
    match mime {
        "message/rfc822" => ".eml",
        "text/plain" => ".txt",
        "text/calendar" => ".ics",
        "text/vcard" => ".vcf",
        "application/pdf" => ".pdf",
        "image/png" => ".png",
        "image/jpeg" => ".jpg",
        "image/gif" => ".gif",
        "image/webp" => ".webp",
        _ => "",
    }
}
