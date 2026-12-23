//! Where a link really leads, and whether its text says something else.

use url::{Host, Url};

use crate::text::is_invisible;
use crate::{Link, LinkWarning};

/// Browsers accept more, but no honest mail needs it.
pub const LONGEST: usize = 8 * 1024;

/// `None` if the address is nothing Barre opens. The text stays then, without a
/// link.
pub fn link(href: &str, text: &str, strip: bool) -> Option<Link> {
    if href.len() > LONGEST {
        return None;
    }
    let mut url = Url::parse(href).ok()?;
    let host = match url.scheme() {
        "https" | "http" => url.host()?.to_owned(),
        "mailto" => Host::parse(url.path().rsplit_once('@')?.1).ok()?,
        _ => return None,
    };
    if strip {
        strip_tracking(&mut url);
    }
    let name = host.to_string();
    let warning = match host {
        Host::Ipv4(_) | Host::Ipv6(_) => Some(LinkWarning::IpAddress),
        Host::Domain(_) if name.split('.').any(|part| part.starts_with("xn--")) => {
            Some(LinkWarning::LookAlike)
        }
        Host::Domain(_) if names_other_host(text, &name) => Some(LinkWarning::TextNamesOtherHost),
        Host::Domain(_) => None,
    };
    Some(Link {
        url: url.into(),
        host: name,
        warning,
    })
}

fn names_other_host(text: &str, host: &str) -> bool {
    let host = without_www(host);
    // Whatever cannot be seen cannot separate two parts of a name either.
    let text: String = text.chars().filter(|c| !is_unseen(*c)).collect();
    text.split_whitespace().flat_map(hosts_in).any(|named| {
        let rest = host.strip_suffix(without_www(&named));
        !rest.is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
    })
}

/// Emoji and some scripts need joiners and selectors, so the text keeps them.
fn is_unseen(c: char) -> bool {
    is_invisible(c)
        || matches!(c, '\u{200C}'..='\u{200F}' | '\u{FE00}'..='\u{FE0F}' | '\u{E0000}'..='\u{E0FFF}')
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
        if !next.starts_with('@') || in_url {
            found.extend(host_in(name, in_url));
        }
    }
    found
}

/// Letters, their accents, and everything that is read as a dot.
fn can_be_in_host(c: char) -> bool {
    c.is_alphanumeric()
        || matches!(
            c,
            '-' | '_' | '.' | '\u{2024}' | '\u{3002}' | '\u{FF0E}' | '\u{FF61}'
        )
        || matches!(c, '\u{0300}'..='\u{036F}')
}

fn host_in(name: &str, sure: bool) -> Option<String> {
    let name = name.replace('\u{2024}', ".").to_lowercase();
    let name = name.trim_matches(['.', '-', '_']);
    // No host is longer, and `more...now` is a sentence.
    if name.len() > 1_000 || name.contains("..") {
        return None;
    }
    let sure = sure || name.starts_with("www.");
    let name = match Host::parse(name) {
        Ok(Host::Domain(name)) => name,
        Ok(_) => return None,
        // It looks like a host and is none, so it cannot be the target.
        Err(_) => name.to_owned(),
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

/// Takes out what only tells the site who clicked. The other parameters stay as
/// they were written.
fn strip_tracking(url: &mut Url) {
    let Some(query) = url.query() else {
        return;
    };
    let tracks = |pair: &&str| {
        let key = url::form_urlencoded::parse(pair.as_bytes()).next();
        key.is_some_and(|(key, _)| {
            let key = key.to_lowercase();
            key.starts_with("utm_") || TRACKING.contains(&key.as_str())
        })
    };
    let all: Vec<_> = query.split('&').collect();
    let kept: Vec<_> = all.iter().copied().filter(|pair| !tracks(pair)).collect();
    if kept.len() == all.len() {
        return;
    }
    let kept = kept.join("&");
    url.set_query(Some(kept.as_str()).filter(|kept| !kept.is_empty()));
}

const TRACKING: [&str; 10] = [
    "_hsenc", "_hsmi", "dclid", "fbclid", "gbraid", "gclid", "mc_eid", "msclkid", "wbraid", "yclid",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::LinkWarning;

    fn warning(href: &str, text: &str) -> Option<LinkWarning> {
        link(href, text, true).expect("a link").warning
    }

    #[test]
    fn only_web_and_mail_addresses_are_links() {
        for href in [
            "javascript:alert(1)",
            "JaVaScRiPt:alert(1)",
            "java\nscript:alert(1)",
            "data:text/html,x",
            "file:///C:/Windows/notepad.exe",
            r"\\server\share\run.exe",
            "ms-word:ofe|u|https://evil.example/a.docx",
            "/relative",
            "#top",
            "",
            "https://",
            "http://[::1",
        ] {
            assert_eq!(link(href, "x", true), None, "{href}");
        }
        let long = format!("https://a.example/{}", "a".repeat(20_000));
        assert_eq!(link(&long, "x", true), None);
        let mail = link("mailto:mia@example.com?subject=Hi", "Mia", true).unwrap();
        assert_eq!(mail.host, "example.com");
        let web = link(" HTTPS://Example.COM/A ", "x", true).unwrap();
        assert_eq!(
            (web.url.as_str(), web.host.as_str()),
            ("https://example.com/A", "example.com")
        );
    }

    #[test]
    fn a_text_that_names_another_host_warns() {
        let other = Some(LinkWarning::TextNamesOtherHost);
        for text in [
            "paypal.com",
            "PayPal.com",
            "https://www.paypal.com/login",
            "Go to paypal.com now",
            "(paypal.com)",
            "service@paypal.com",
            "pay\u{200B}pal.com",
            "paypal\u{FF0E}com",
            "https://evil.example.paypal.com",
            "bank.de/konto",
            "paypal\u{200D}.com",
            "paypal\u{200C}.com",
            "paypal.com\u{FE0F}",
            "paypal.com:login",
            "paypal.com|login",
            "Login/paypal.com",
            "evil.example|paypal.com",
            "https://paypal.com@evil.example/",
            "paypal\u{2024}com",
            "paypa\u{0142}\u{0301}.com",
        ] {
            assert_eq!(warning("https://evil.example/", text), other, "{text}");
        }
        assert_eq!(
            warning("https://paypal.com.evil.example/", "paypal.com"),
            other
        );
        assert_eq!(warning("https://notpaypal.com/", "paypal.com"), other);
        assert_eq!(warning("mailto:a@evil.example", "help@bank.example"), other);
    }

    #[test]
    fn an_honest_text_does_not_warn() {
        for (href, text) in [
            ("https://paypal.com/", "paypal.com"),
            ("https://www.paypal.com/", "paypal.com"),
            ("https://paypal.com/", "www.paypal.com"),
            ("https://login.paypal.com/", "paypal.com"),
            ("https://a.example/", "Open the invoice.pdf"),
            ("https://a.example/", "Version 2.0 is out... e.g. now"),
            ("https://a.example/", "photo.jpg, report.docx"),
            ("https://a.example/", "14.30 Uhr"),
            ("https://a.example/", ""),
            ("mailto:mia@example.com", "mia@example.com"),
            ("mailto:mia@example.com", "mia.berger@example.com"),
            ("https://a.example/", "a.example:8080/x=paypal.com"),
            (
                "https://a.example/",
                "https://a.example/?to=https://b.example",
            ),
            ("https://a.example/", "»a.example«, more...now"),
        ] {
            assert_eq!(warning(href, text), None, "{text}");
        }
    }

    #[test]
    fn look_alikes_and_numbers_warn() {
        let alike = Some(LinkWarning::LookAlike);
        assert_eq!(warning("https://xn--pypal-4ve.com/", "Log in"), alike);
        // The Cyrillic "а".
        assert_eq!(
            warning("https://p\u{430}ypal.com/", "p\u{430}ypal.com"),
            alike
        );
        for href in [
            "http://203.0.113.7/",
            "http://3405803783/",
            "http://[2001:db8::1]/",
        ] {
            assert_eq!(
                warning(href, "Log in"),
                Some(LinkWarning::IpAddress),
                "{href}"
            );
        }
    }

    #[test]
    fn tracking_leaves_the_address() {
        let url = |href, strip| link(href, "x", strip).unwrap().url;
        let href = "https://a.example/p?id=7&utm_source=n&UTM_Medium=m&gclid=1&fbclid=2&mc_eid=3&q=a%20b#x";
        assert_eq!(url(href, true), "https://a.example/p?id=7&q=a%20b#x");
        assert_eq!(url(href, false), href);
        assert_eq!(
            url("https://a.example/?utm_id=1", true),
            "https://a.example/"
        );
        assert_eq!(
            url("https://a.example/?u%74m_id=1&&b", true),
            "https://a.example/?&b"
        );
    }
}
