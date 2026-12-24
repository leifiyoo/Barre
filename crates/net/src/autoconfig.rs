//! Finds the mail servers of a domain that Barre does not know.
//!
//! The format is the one that Thunderbird started and many providers offer.

use roxmltree::{Document, Node};

use crate::Security;
use crate::http::Http;

/// Where the mail of a domain is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Discovered {
    pub imap: Found,
    pub smtp: Found,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub host: String,
    pub port: u16,
    pub security: Security,
    pub user: UserName,
}

/// What the server wants as the user name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserName {
    Address,
    /// Only what is before the `@`.
    LocalPart,
}

/// Asks the domain itself, then the public list of Mozilla. Both see the domain
/// and nothing else. It blocks.
pub fn discover(domain: &str, http: &dyn Http) -> Option<Discovered> {
    let domain = domain.to_ascii_lowercase();
    if !is_public_name(&domain) {
        return None;
    }
    let places = [
        format!("https://autoconfig.{domain}/mail/config-v1.1.xml"),
        format!("https://{domain}/.well-known/autoconfig/mail/config-v1.1.xml"),
        format!("https://autoconfig.thunderbird.net/v1.1/{domain}"),
    ];
    let mut answers = places.iter().filter_map(|place| http.get(place));
    answers.find_map(|answer| read(std::str::from_utf8(&answer).ok()?, &domain))
}

/// A whole name of the public internet. It goes into an address, so nothing else
/// may be in it.
fn is_public_name(domain: &str) -> bool {
    let labels: Vec<_> = domain.split('.').collect();
    let last_is_text = labels
        .last()
        .is_some_and(|last| last.chars().any(|c| c.is_ascii_alphabetic()));
    domain.len() <= 253 && labels.len() >= 2 && last_is_text && labels.into_iter().all(is_label)
}

fn is_label(label: &str) -> bool {
    let fits = !label.is_empty() && label.len() <= 63;
    let clean = label
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
    fits && clean && !label.starts_with('-') && !label.ends_with('-')
}

/// `None` unless it names a server for each direction that Barre can use.
fn read(text: &str, domain: &str) -> Option<Discovered> {
    let document = Document::parse(text).ok()?;
    let provider = document
        .root_element()
        .children()
        .find(|node| node.has_tag_name("emailProvider"))?;
    let first = |tag: &str, kind: &str| {
        provider
            .children()
            .filter(|node| node.has_tag_name(tag) && node.attribute("type") == Some(kind))
            .find_map(|node| server(node, domain))
    };
    Some(Discovered {
        imap: first("incomingServer", "imap")?,
        smtp: first("outgoingServer", "smtp")?,
    })
}

/// `None` if it is not encrypted or takes no password.
fn server(node: Node<'_, '_>, domain: &str) -> Option<Found> {
    let texts = |tag: &'static str| {
        let all = node.children().filter(move |child| child.has_tag_name(tag));
        all.filter_map(|child| child.text().map(str::trim))
    };
    let text = |tag| texts(tag).next();
    let security = match text("socketType")? {
        "SSL" => Security::Tls,
        "STARTTLS" => Security::StartTls,
        _ => return None,
    };
    let takes_password = |way: &str| matches!(way, "password-cleartext" | "plain");
    if text("authentication").is_some() && !texts("authentication").any(takes_password) {
        return None;
    }
    let host = text("hostname")?.replace("%EMAILDOMAIN%", domain);
    let host = host.to_ascii_lowercase();
    Some(Found {
        port: text("port")?.parse().ok().filter(|port| *port > 0)?,
        security,
        user: match text("username") {
            Some("%EMAILLOCALPART%") => UserName::LocalPart,
            _ => UserName::Address,
        },
        host: is_public_name(&host).then_some(host)?,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::Mutex;

    use super::*;

    #[derive(Default)]
    struct Fake {
        files: HashMap<&'static str, String>,
        asked: Mutex<Vec<String>>,
    }

    impl Http for Fake {
        fn get(&self, url: &str) -> Option<Vec<u8>> {
            self.asked.lock().unwrap().push(url.to_owned());
            Some(self.files.get(url)?.clone().into_bytes())
        }
    }

    const OWN: &str = "https://autoconfig.example.com/mail/config-v1.1.xml";
    const WELL_KNOWN: &str = "https://example.com/.well-known/autoconfig/mail/config-v1.1.xml";
    const MOZILLA: &str = "https://autoconfig.thunderbird.net/v1.1/example.com";

    fn config(servers: &str) -> String {
        format!(
            "<?xml version=\"1.0\"?>\n<clientConfig version=\"1.1\"><emailProvider \
             id=\"example.com\"><domain>example.com</domain>{servers}</emailProvider>\
             </clientConfig>"
        )
    }

    fn entry(tag: &str, kind: &str, host: &str, port: &str, socket: &str) -> String {
        format!(
            "<{tag} type=\"{kind}\"><hostname>{host}</hostname><port>{port}</port>\
             <socketType>{socket}</socketType><username>%EMAILADDRESS%</username>\
             <authentication>password-cleartext</authentication></{tag}>"
        )
    }

    fn incoming(host: &str, socket: &str) -> String {
        entry("incomingServer", "imap", host, "993", socket)
    }

    fn outgoing(host: &str, socket: &str) -> String {
        entry("outgoingServer", "smtp", host, "587", socket)
    }

    fn good(name: &str) -> String {
        config(&(incoming(name, "SSL") + &outgoing(name, "STARTTLS")))
    }

    #[test]
    fn the_domain_itself_is_asked_before_the_public_list() {
        let all = [
            (OWN, "own.example.com"),
            (WELL_KNOWN, "well.example.com"),
            (MOZILLA, "list.example.com"),
        ];
        for skip in 0..all.len() {
            let files = all[skip..].iter().map(|(url, name)| (*url, good(name)));
            let fake = Fake {
                files: files.collect(),
                ..Fake::default()
            };
            let found = discover("Example.com", &fake).unwrap();
            assert_eq!(found.imap.host, all[skip].1);
            assert_eq!(found.imap.security, Security::Tls);
            assert_eq!(
                (found.smtp.port, found.smtp.security),
                (587, Security::StartTls)
            );
            // Nobody hears more than the domain, and no more than needed.
            let asked: Vec<_> = all[..=skip].iter().map(|(url, _)| *url).collect();
            assert_eq!(*fake.asked.lock().unwrap(), asked);
        }
    }

    #[test]
    fn servers_without_encryption_are_dropped() {
        let find = |servers: String| read(&config(&servers), "example.com");
        for socket in ["plain", "", "ssl or so"] {
            assert_eq!(
                find(incoming("a.example", socket) + &outgoing("b.example", "SSL")),
                None
            );
            assert_eq!(
                find(incoming("a.example", "SSL") + &outgoing("b.example", socket)),
                None
            );
        }
        // The next one is encrypted.
        let two = incoming("a.example", "plain") + &incoming("c.example", "STARTTLS");
        let found = find(two + &outgoing("b.example", "SSL")).unwrap();
        assert_eq!(found.imap.host, "c.example");
    }

    #[test]
    fn a_bad_answer_does_not_hide_a_good_one() {
        let bad = [
            String::new(),
            "<html>Not found</html>".into(),
            good("no name"),
            good("a.example/x"),
            good("127.0.0.1"),
            good("localhost"),
            config(&incoming("a.example", "SSL")),
            config(&incoming("a.example", "SSL").replace("993", "0")),
            config(&good("a.example").replace("password-cleartext", "OAuth2")),
            "<!DOCTYPE a [<!ENTITY b \"c\">]>".to_owned() + &good("a.example"),
            "<a>".repeat(50_000),
        ];
        for bad in bad {
            let files = HashMap::from([(OWN, bad.clone()), (MOZILLA, good("list.example.com"))]);
            let fake = Fake {
                files,
                ..Fake::default()
            };
            let found = discover("example.com", &fake).unwrap();
            let start: String = bad.chars().take(80).collect();
            assert_eq!(found.smtp.host, "list.example.com", "{start}");
        }
    }

    #[test]
    fn placeholders_are_filled_in() {
        let text = good("mail.%EMAILDOMAIN%").replace("%EMAILADDRESS%", "%EMAILLOCALPART%");
        let found = read(&text, "example.com").unwrap();
        assert_eq!(found.imap.host, "mail.example.com");
        assert_eq!(found.imap.user, UserName::LocalPart);
    }

    #[test]
    fn only_a_real_domain_is_looked_up() {
        let fake = Fake::default();
        for domain in [
            "",
            "localhost",
            "example.com/x",
            "example.com?a=b",
            "mia@example.com",
            "10.0.0.1",
            "a..b",
            "-a.example",
            "exämple.com",
            "example.com:444",
        ] {
            assert_eq!(discover(domain, &fake), None, "{domain}");
        }
        assert!(fake.asked.lock().unwrap().is_empty());
    }
}
