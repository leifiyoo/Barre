//! Text whose mail does not say how it is written.

use std::borrow::Cow;

use mail_parser::MessagePart;
use mail_parser::decoders::charsets::Charset;

/// Browsers look about this far for it.
const HEAD: usize = 4 * 1024;

/// The text of a part. Without a known charset in the header it is UTF-8 if it
/// can be, then what the HTML says, then what old western programs write.
pub fn text<'m>(part: &MessagePart<'m>) -> Option<Cow<'m, str>> {
    let kind = part.content_type();
    let named = kind.as_ref().and_then(|kind| kind.attribute("charset"));
    if named.is_some_and(|name| Charset::from_label(name.as_bytes()).is_some()) {
        return part.text();
    }
    let is_utf8 = !part.is_text() || std::str::from_utf8(&part.decoded()).is_ok();
    if is_utf8 {
        return part.text();
    }
    let bytes = part.decoded();
    let name = in_html(&bytes).unwrap_or_else(|| "windows-1252".into());
    let charset = Charset::from_label(name.as_bytes())?;
    Some(charset.decode(&bytes).into_owned().into())
}

/// The charset in `<meta charset=..>` or `<meta content="..; charset=..">`.
fn in_html(bytes: &[u8]) -> Option<String> {
    let head = bytes.get(..HEAD).unwrap_or(bytes);
    let head = String::from_utf8_lossy(head).to_ascii_lowercase();
    let mut tags = head.split("<meta").skip(1);
    tags.find_map(|tag| {
        let tag = tag.split('>').next()?;
        let (_, value) = tag.split_once("charset")?;
        let value = value.trim_start().strip_prefix('=')?.trim_start();
        let value = value.trim_start_matches(['"', '\'']);
        let end = |c: char| !c.is_ascii_alphanumeric() && !matches!(c, '-' | '_' | ':' | '.');
        let name = value.split(end).next()?;
        // It could be read as plain letters, so it is none of the wide ones.
        let wide = ["utf-16", "utf-7", "utf-8", "utf-32", "unicode"];
        let fits = !wide.iter().any(|wide| name.starts_with(wide));
        (fits && Charset::from_label(name.as_bytes()).is_some()).then(|| name.to_owned())
    })
}
