use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use ammonia::{Builder, UrlRelative};

/// Longer mails are cut here. Pictures inside the address of a picture are the
/// usual reason for such a size, and those are not shown anyway.
const MOST: usize = 8 * 1024 * 1024;

/// Everything that has a meaning in `blocks`. The rest loses its tag and keeps
/// its text.
pub const TAGS: [&str; 62] = [
    "a",
    "address",
    "article",
    "aside",
    "b",
    "big",
    "blockquote",
    "br",
    "caption",
    "center",
    "cite",
    "code",
    "dd",
    "del",
    "details",
    "div",
    "dl",
    "dt",
    "em",
    "fieldset",
    "figcaption",
    "figure",
    "font",
    "footer",
    "form",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "hr",
    "i",
    "img",
    "ins",
    "kbd",
    "legend",
    "li",
    "main",
    "ol",
    "p",
    "pre",
    "s",
    "samp",
    "section",
    "small",
    "span",
    "strike",
    "strong",
    "sub",
    "summary",
    "sup",
    "table",
    "tbody",
    "td",
    "tfoot",
    "th",
    "thead",
    "tr",
    "tt",
    "u",
];

/// These go away together with what is in them.
pub const DROPPED: [&str; 19] = [
    "applet", "audio", "button", "canvas", "embed", "frame", "frameset", "iframe", "math",
    "noembed", "noframes", "noscript", "object", "script", "select", "style", "svg", "template",
    "video",
];

/// Browsers show the text in these, but it is not part of the letter.
pub const DROPPED_TEXT: [&str; 4] = ["title", "textarea", "xmp", "plaintext"];

static CLEANER: LazyLock<Builder<'static>> = LazyLock::new(|| {
    let mut cleaner = Builder::empty();
    let attributes = HashMap::from([
        ("a", HashSet::from(["href"])),
        ("img", HashSet::from(["src", "alt", "width", "height"])),
        ("table", HashSet::from(["role"])),
    ]);
    cleaner
        .tags(HashSet::from(TAGS).into_iter().chain(["ul"]).collect())
        .clean_content_tags(DROPPED.into_iter().chain(DROPPED_TEXT).collect())
        .tag_attributes(attributes)
        // Read for what is hidden, and never handed on.
        .generic_attributes(HashSet::from(["style", "hidden"]))
        .url_schemes(HashSet::from(["https", "http", "mailto", "cid"]))
        .url_relative(UrlRelative::Deny)
        .link_rel(None)
        .strip_comments(true);
    cleaner
});

/// Tags that are nested into each other cost the parser quadratic time. So many
/// take it about a second, and no newsletter comes close.
pub const MOST_TAGS: usize = 20_000;

/// Where there are too many tags, or the end.
pub fn tags_end(html: &str) -> usize {
    let bytes = html.as_bytes().windows(2).enumerate();
    let mut tags = bytes.filter(|(_, pair)| pair[0] == b'<' && pair[1].is_ascii_alphabetic());
    tags.nth(MOST_TAGS).map_or(html.len(), |(place, _)| place)
}

/// HTML with only the tags and attributes above, and well nested. True if the
/// end is missing.
pub fn clean(html: &str) -> (String, bool) {
    let end = html.floor_char_boundary(tags_end(html).min(MOST));
    let part = html.get(..end).unwrap_or(html);
    (CLEANER.clean(part).to_string(), end < html.len())
}
