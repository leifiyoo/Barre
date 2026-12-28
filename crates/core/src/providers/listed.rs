//! Providers that take a password, known by their domains. They are in
//! `listed.tsv`, which the guides on the website use too.

use std::sync::LazyLock;

use super::{as_user, server, start_tls};
use crate::protocol::ServerAddress;

/// One line of the list. The top of the list explains the fields.
#[derive(Debug, PartialEq, Eq)]
pub struct Listed {
    id: &'static str,
    pub(super) name: &'static str,
    domains: &'static str,
    imap: Host,
    smtp: Host,
    how: &'static str,
    /// Where to create the password or to switch on IMAP.
    page: &'static str,
}

#[derive(Debug, PartialEq, Eq)]
struct Host {
    name: &'static str,
    port: u16,
    starts_plain: bool,
}

/// Proton's Bridge, which runs on this computer.
const BRIDGE: &str = "127.0.0.1";

static LISTED: LazyLock<Vec<Listed>> = LazyLock::new(|| lines().filter_map(read).collect());

/// Without the notes and the names of the columns.
fn lines() -> impl Iterator<Item = &'static str> {
    include_str!("listed.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .skip(1)
}

fn read(line: &'static str) -> Option<Listed> {
    let mut cells = line.split('\t');
    let mut next = || cells.next();
    let (id, name, domains) = (next()?, next()?, next()?);
    let (imap, smtp) = (host(next()?)?, host(next()?)?);
    let how = next().unwrap_or_default();
    // The website needs what the provider calls the password and where it is.
    let mut rest = cells.skip(2);
    let help = rest.next().unwrap_or_default();
    let action = rest.next().unwrap_or(help);
    Some(Listed {
        id,
        name,
        domains,
        imap,
        smtp,
        how,
        page: action,
    })
}

/// `imap.example.com:993`, with a plus at the end if it starts plain.
fn host(text: &'static str) -> Option<Host> {
    let (name, port) = text.split_once(':')?;
    Some(Host {
        name,
        port: port.trim_end_matches('+').parse().ok()?,
        starts_plain: port.ends_with('+'),
    })
}

pub(super) fn of(domain: &str) -> Option<&'static Listed> {
    let is = |test: fn(&str, &str) -> bool| {
        LISTED
            .iter()
            .find(|one| one.domains.split(' ').any(|theirs| test(theirs, domain)))
    };
    // `tampabay.rr.com` has other servers than the rest below `rr.com`.
    is(|theirs, domain| theirs == domain)
        .or_else(|| is(|theirs, domain| theirs.starts_with('.') && domain.ends_with(theirs)))
}

/// The servers on the internet. Bridge has a certificate of its own, which the
/// user confirms.
pub(super) fn hosts() -> impl Iterator<Item = &'static str> {
    LISTED
        .iter()
        .flat_map(|one| [one.imap.name, one.smtp.name])
        .filter(|host| *host != BRIDGE)
}

impl Listed {
    fn has(&self, word: &str) -> bool {
        self.how.split(' ').any(|one| one == word)
    }

    /// `user` is the part of the address before the @.
    pub(super) fn servers(&self, user: Option<String>) -> (ServerAddress, ServerAddress) {
        let user = user.filter(|_| self.has("name"));
        let one = |host: &Host| {
            let address = match host.starts_plain {
                true => ServerAddress {
                    port: host.port,
                    ..start_tls(host.name)
                },
                false => server(host.name, host.port),
            };
            as_user(address, user.clone())
        };
        (one(&self.imap), one(&self.smtp))
    }

    pub(super) fn password(&self) -> &'static str {
        match self.id {
            "t-online" => "E-mail password",
            "proton" => "Bridge password",
            _ if self.has("app") => "App password",
            _ => "Password",
        }
    }

    pub(super) fn page(&self) -> Option<(&'static str, &'static str)> {
        let label = match self.id {
            "t-online" => "Create e-mail password",
            "proton" => return Some(("Get Proton Mail Bridge", "https://proton.me/mail/bridge")),
            _ if self.has("app") => "Create app password",
            _ if self.has("switch") => "Switch on IMAP",
            _ => return None,
        };
        Some((label, self.page))
    }

    pub(super) fn before(&self) -> Option<&'static str> {
        Some(match self.id {
            "t-online" => "It needs its own e-mail password, not your Telekom password.",
            "proton" => "Start Proton Mail Bridge first. It shows the password to use here.",
            "zoho" => "Switch on IMAP in Zoho Mail first. Free accounts may not have it.",
            _ if self.has("app") && self.has("switch") => {
                "On its website, switch on IMAP and create an app password. Paste it here."
            }
            _ if self.has("app") => "On its website, create an app password. Paste it here.",
            _ if self.has("switch") => "Switch on IMAP on its website first.",
            _ if self.has("2fa") => "With two-factor sign-in, it wants an app password.",
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn every_line_can_be_read() {
        assert_eq!(LISTED.len(), lines().count());
        for one in LISTED.iter() {
            assert!(one.page.starts_with("http"), "{}", one.id);
            for host in [&one.imap, &one.smtp] {
                assert!(host.name.contains('.') && host.port > 0, "{}", one.id);
            }
            for word in one.how.split_terminator(' ') {
                let known = ["app", "2fa", "switch", "plan", "rules", "name", "bridge"];
                assert!(known.contains(&word), "{}: {word}", one.id);
            }
        }
    }

    #[test]
    fn a_domain_belongs_to_one_line() {
        let mut seen = HashSet::new();
        for one in LISTED.iter() {
            for domain in one.domains.split_terminator(' ') {
                assert_eq!(domain, domain.to_lowercase());
                assert!(seen.insert(domain), "{domain}");
            }
        }
    }
}
