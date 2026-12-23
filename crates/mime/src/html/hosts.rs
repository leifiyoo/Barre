//! Finds the hosts that a text names, also when it tries to hide them.

use url::Host;

use crate::text::is_invisible;

/// Whether the text shows a host that is not this one or a domain above it.
pub fn names_other(text: &str, host: &str) -> bool {
    let host = without_www(host);
    let names_other = |text: &str| {
        text.split_whitespace().flat_map(hosts_in).any(|named| {
            let rest = host.strip_suffix(without_www(&named));
            !rest.is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
        })
    };
    // Whatever cannot be seen cannot separate two parts of a name either.
    let text: String = text.chars().filter(|c| !is_unseen(*c)).collect();
    // A thin space can be taken for a gap or overlooked.
    names_other(&text) || text.contains(is_thin) && names_other(&text.replace(is_thin, ""))
}

/// Emoji and some scripts need joiners and selectors, so the text keeps them.
fn is_unseen(c: char) -> bool {
    is_invisible(c)
        || matches!(
            c,
            '\u{061C}' | '\u{115F}' | '\u{1160}' | '\u{17B4}' | '\u{17B5}' | '\u{180B}'..='\u{180F}'
                | '\u{200C}'..='\u{200F}' | '\u{206A}'..='\u{206F}' | '\u{3164}' | '\u{FE00}'..='\u{FE0F}'
                | '\u{FFA0}' | '\u{FFF0}'..='\u{FFFB}' | '\u{1BCA0}'..='\u{1BCA3}'
                | '\u{1D173}'..='\u{1D17A}' | '\u{E0000}'..='\u{E0FFF}'
        )
}

fn is_thin(c: char) -> bool {
    matches!(
        c,
        '\u{2005}'..='\u{200A}' | '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}'
    )
}

fn is_dot(c: char) -> bool {
    matches!(
        c,
        '.' | '\u{2024}' | '\u{3002}' | '\u{A4F8}' | '\u{FE52}' | '\u{FF0E}' | '\u{FF61}'
    )
}

fn without_www(host: &str) -> &str {
    host.strip_prefix("www.").unwrap_or(host)
}

/// The hosts that a word of the text names: `paypal.com`, `mia@paypal.com` and
/// `https://paypal.com/login` all name `paypal.com`. What follows a host as a
/// path is no host.
fn hosts_in(word: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = word;
    while let Some(start) = rest.find(can_be_in_host) {
        let (between, after) = rest.split_at_checked(start).unwrap_or((rest, ""));
        if !found.is_empty() && between.contains(['/', '?', '#', '\\']) {
            break;
        }
        let end = after.find(|c| !can_be_in_host(c)).unwrap_or(after.len());
        let (name, next) = after.split_at_checked(end).unwrap_or((after, ""));
        rest = next;
        let in_url = between.ends_with("://");
        // The user of a mail address. In a web address it is a trick.
        let is_user = !in_url
            && next.strip_prefix('@').is_some_and(|after| {
                let end = after.find(|c| !can_be_in_host(c)).unwrap_or(after.len());
                let host = after.get(..end).unwrap_or_default();
                parts(host).any(|part| host_in(part, false).is_some())
            });
        if !is_user {
            found.extend(parts(name).filter_map(|part| host_in(part, in_url)));
        }
    }
    found
}

/// `paypal.com..login` still names a host, `more...now` does not.
fn parts(name: &str) -> impl Iterator<Item = &str> {
    let mut after_dot = false;
    name.split(move |c| {
        let second = after_dot && is_dot(c);
        after_dot = is_dot(c);
        second
    })
}

/// Letters, their accents, and everything that is read as a dot.
fn can_be_in_host(c: char) -> bool {
    c.is_alphanumeric() || is_dot(c) || matches!(c, '-' | '_' | '\u{0300}'..='\u{036F}')
}

fn host_in(name: &str, sure: bool) -> Option<String> {
    let name = name.replace(is_dot, ".").to_lowercase();
    let name = name.trim_matches(['.', '-', '_']);
    let sure = sure || name.starts_with("www.");
    // No host is longer than this.
    let parsed = (name.len() <= 1_000).then(|| Host::parse(name));
    let name = match parsed {
        Some(Ok(Host::Domain(name))) => name,
        Some(Ok(_)) => return None,
        // It looks like a host and is none, so it cannot be the target.
        Some(Err(_)) | None => name.to_owned(),
    };
    let (_, ending) = name.trim_end_matches('.').rsplit_once('.')?;
    let ending_fits = ending.len() >= 2 && !ending.contains(|c: char| c.is_ascii_digit())
        || ending.starts_with("xn--");
    (ending_fits && (sure || !FILES.contains(&ending))).then_some(name)
}

/// Endings of files that are no top-level domains. `invoice.pdf` is no host.
const FILES: [&str; 26] = [
    "bmp", "csv", "doc", "docx", "eml", "exe", "gif", "htm", "html", "ics", "jpeg", "jpg", "js",
    "json", "mp3", "mp4", "odt", "pdf", "png", "ppt", "pptx", "txt", "vcf", "xls", "xlsx", "xml",
];
