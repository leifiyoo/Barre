//! HTML for the mails that are drawn the way their sender made them, and which
//! mails those are.
//!
//! Colors, sizes and style sheets stay. Everything that could act or load
//! something else than a picture goes. Only `barre-page` reads the result, and it
//! has neither scripts nor a network.

use std::collections::{HashMap, HashSet};

use ammonia::{Builder, UrlRelative};
use html5ever::tokenizer::Tag;

use super::pieces::{Piece, attribute, split};
use super::sanitize::{DROPPED, DROPPED_TEXT, TAGS, tags_end};
use super::shown;

/// Longer mails are read as text. No newsletter comes close, and the renderer
/// would take seconds.
const MOST: usize = 2 * 1024 * 1024;

const ANYWHERE: [&str; 14] = [
    "align",
    "background",
    "bgcolor",
    "border",
    "cellpadding",
    "cellspacing",
    "class",
    "dir",
    "height",
    "hidden",
    "id",
    "style",
    "valign",
    "width",
];
const BODY: [&str; 7] = [
    "background",
    "bgcolor",
    "class",
    "dir",
    "id",
    "style",
    "text",
];

/// `cid:` names a picture by a word of the sender. It becomes the number of the
/// part, which the rest of Barre knows. This happens while the page is written:
/// a change to finished HTML could open a tag that was only text before.
fn cleaner(parts: &HashMap<String, u32>) -> Builder<'static> {
    let parts = parts.clone();
    let mut cleaner = Builder::empty();
    let dropped = DROPPED.into_iter().filter(|&tag| tag != "style");
    cleaner
        .tags(
            TAGS.into_iter()
                .chain(["ul", "style", "col", "colgroup"])
                .collect(),
        )
        .clean_content_tags(dropped.chain(DROPPED_TEXT).collect())
        .generic_attributes(HashSet::from(ANYWHERE))
        .tag_attributes(HashMap::from([
            ("a", HashSet::from(["href"])),
            ("img", HashSet::from(["src", "alt"])),
            ("font", HashSet::from(["color", "face", "size"])),
            ("td", HashSet::from(["colspan", "rowspan", "nowrap"])),
            ("th", HashSet::from(["colspan", "rowspan", "nowrap"])),
            ("col", HashSet::from(["span"])),
            ("ol", HashSet::from(["type", "start"])),
            ("li", HashSet::from(["type", "value"])),
        ]))
        .url_schemes(HashSet::from(["https", "http", "mailto", "cid"]))
        .url_relative(UrlRelative::Deny)
        .link_rel(None)
        .strip_comments(true)
        .attribute_filter(move |tag, name, value| {
            let Some(id) = value.trim().strip_prefix("cid:") else {
                return Some(value.into());
            };
            let part = parts.get(id).or_else(|| parts.get(&percent(id)))?;
            (tag == "img" && name == "src").then(|| format!("part:{part}").into())
        });
    cleaner
}

/// The cleaned page, if somebody designed this mail. `parts` are the pictures
/// inside the mail: their addresses become `part:` and the number. `bulk` says
/// that the mail went out to a list.
pub fn read(html: &str, parts: &HashMap<String, u32>, bulk: bool) -> Option<String> {
    if html.len() > MOST || tags_end(html) < html.len() {
        return None;
    }
    let body = body(html);
    // Before the cleaner, so that nothing it leaves out can come back together.
    let clean = cleaner(parts)
        .clean(&without_foreign_rules(html))
        .to_string();
    let pieces = split(&clean);
    if pieces.cut || !is_designed(body.as_ref(), &pieces.list, &clean, bulk) {
        return None;
    }
    let mut page = String::with_capacity(clean.len() + 128);
    page.push_str("<!doctype html><html><body");
    for name in BODY {
        if let Some(value) = body.as_ref().and_then(|tag| attribute(tag, name)) {
            page.push_str(&format!(" {name}=\"{}\"", escape(value)));
        }
    }
    page.push('>');
    page.push_str(&clean);
    page.push_str("</body></html>");
    Some(page)
}

/// Whether a picture is so small that it only reports that the mail was opened.
pub fn is_pixel<'a>(attribute: impl Fn(&str) -> Option<&'a str>) -> bool {
    shown::is_pixel(&attribute)
}

/// The cleaner reads a fragment, and that has no `body`. Its color and style
/// matter most.
fn body(html: &str) -> Option<Tag> {
    let start = find(html, "<body", 0)?;
    let end = html.floor_char_boundary(start.saturating_add(16 * 1024));
    let first = split(html.get(start..end)?).list.into_iter().next()?;
    match first {
        Piece::Open(tag) if &*tag.name == "body" => Some(tag),
        _ => None,
    }
}

/// Somebody chose the color of a box or a button, or laid pictures out in
/// tables. A letter between people has neither. It stays text, which can be
/// selected and follows the dark theme. A mail to a list with a table or a
/// picture, such as a receipt on white, is designed too.
fn is_designed(body: Option<&Tag>, pieces: &[Piece], html: &str, bulk: bool) -> bool {
    let colored = |tag: &Tag| {
        let style = attribute(tag, "style").unwrap_or_default();
        attribute(tag, "bgcolor").is_some_and(is_color)
            || attribute(tag, "background").is_some_and(|url| !url.trim().is_empty())
            || has_background(style)
    };
    if body.is_some_and(colored)
        || sheets(html).any(|(from, to)| html.get(from..to).is_some_and(has_background))
    {
        return true;
    }
    let (mut tables, mut pictures) = (0, 0);
    for piece in pieces {
        match piece {
            Piece::Open(tag) => {
                tables += usize::from(&*tag.name == "table");
                // A marked word is no design, a button is one.
                let boxed = super::pieces::is_block(&tag.name) || &*tag.name == "a";
                if boxed && colored(tag) {
                    return true;
                }
            }
            Piece::Single(tag) if &*tag.name == "img" => pictures += 1,
            _ => {}
        }
    }
    if bulk {
        return tables >= 1 || pictures >= 1;
    }
    tables >= 3 && pictures >= 1
}

fn has_background(css: &str) -> bool {
    css.split([';', '{', '}']).any(|rule| {
        let Some((name, value)) = rule.split_once(':') else {
            return false;
        };
        let name = name.trim();
        let is = |wanted: &str| name.eq_ignore_ascii_case(wanted);
        (is("background") || is("background-color")) && is_color(value)
    })
}

/// Not white, and not nothing.
fn is_color(value: &str) -> bool {
    let value = value.trim().to_ascii_lowercase();
    if value.contains("url(") || value.contains("gradient(") {
        return true;
    }
    if let Some((kind, rest)) = value.split_once('(') {
        let numbers = rest
            .split([',', ' ', ')', '/'])
            .filter(|part| !part.is_empty());
        let numbers: Vec<f32> = numbers.map_while(|part| part.parse().ok()).collect();
        let clear = numbers.get(3).is_some_and(|&alpha| alpha <= 0.0);
        let white = numbers.len() >= 3 && numbers.iter().take(3).all(|&part| part >= 250.0);
        return kind.trim().starts_with("rgb") && numbers.len() >= 3 && !clear && !white;
    }
    let first = value.split([' ', '!']).next().unwrap_or_default();
    let hex = first.trim_start_matches('#');
    if matches!(hex.len(), 3 | 6) && hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        let light = |byte: &u8| *byte == b'f';
        // `fafafa` is meant to look white too, `f5f5f5` is not.
        let step = hex.len() / 3;
        return !hex.as_bytes().chunks(step).all(|channel| {
            channel.first().is_some_and(light)
                && channel
                    .get(1)
                    .is_none_or(|second| matches!(second, b'a'..=b'f'))
        });
    }
    !matches!(
        first,
        "" | "none" | "transparent" | "white" | "inherit" | "initial" | "unset" | "window" | "0"
    )
}

/// Where the style sheets start and end.
fn sheets(html: &str) -> impl Iterator<Item = (usize, usize)> + '_ {
    let mut place = 0;
    std::iter::from_fn(move || {
        let tag = find(html, "<style", place)?;
        let start = find(html, ">", tag)? + 1;
        let end = find(html, "</style", start).unwrap_or(html.len());
        place = end;
        Some((start, end))
    })
}

/// Takes `@import` and `@font-face` out of the style sheets. Both only name files
/// on servers.
fn without_foreign_rules(html: &str) -> String {
    let mut kept = String::with_capacity(html.len());
    let mut done = 0;
    for (start, end) in sheets(html) {
        kept.push_str(html.get(done..start).unwrap_or_default());
        let sheet = html.get(start..end).unwrap_or_default();
        let mut place = 0;
        // Each name is searched again only once its last find is behind. A
        // sheet with thousands of one rule would otherwise be read through for
        // the other one each time.
        let mut next = [("@import", ';'), ("@font-face", '}')]
            .map(|(name, last)| (find(sheet, name, 0), name, last));
        loop {
            for (at, name, _) in &mut next {
                if at.is_some_and(|at| at < place) {
                    *at = find(sheet, name, place);
                }
            }
            let found = next
                .iter()
                .filter_map(|(at, _, last)| Some(((*at)?, *last)));
            let Some((from, last)) = found.min() else {
                break;
            };
            kept.push_str(sheet.get(place..from).unwrap_or_default());
            let rest = sheet.get(from..).unwrap_or_default();
            place = rest.find(last).map_or(sheet.len(), |end| from + end + 1);
        }
        kept.push_str(sheet.get(place..).unwrap_or_default());
        done = end;
    }
    kept.push_str(html.get(done..).unwrap_or_default());
    kept
}

fn percent(text: &str) -> String {
    let pair = format!("x={}", text.replace('+', "%2B"));
    let mut pairs = url::form_urlencoded::parse(pair.as_bytes());
    pairs
        .next()
        .map_or_else(String::new, |(_, value)| value.into())
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Like `str::find` from a place on, for ASCII in any case.
fn find(text: &str, wanted: &str, from: usize) -> Option<usize> {
    let bytes = text.as_bytes().get(from..)?;
    let mut windows = bytes.windows(wanted.len());
    windows
        .position(|part| part.eq_ignore_ascii_case(wanted.as_bytes()))
        .map(|place| from + place)
}

#[cfg(test)]
#[path = "page_tests.rs"]
mod tests;
