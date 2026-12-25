//! Providers that take a password, known by their domains.

use super::{server, start_tls};
use crate::protocol::ServerAddress;

#[derive(Debug, PartialEq, Eq)]
pub struct Listed {
    pub(super) name: &'static str,
    domains: &'static [&'static str],
    imap: Host,
    smtp: Host,
    pub(super) password: &'static str,
    pub(super) page: Option<(&'static str, &'static str)>,
    pub(super) before: Option<&'static str>,
}

/// A name, a port and whether it starts without encryption.
type Host = (&'static str, u16, bool);

/// Where most of them differ: the name, the domains and the two servers.
const PLAIN: Listed = Listed {
    name: "",
    domains: &[],
    imap: ("", 993, false),
    smtp: ("", 465, false),
    password: "Password",
    page: None,
    before: None,
};

/// Proton's Bridge, which runs on this computer.
const BRIDGE: &str = "127.0.0.1";

static LISTED: [Listed; 10] = [
    Listed {
        name: "T-Online",
        domains: &["t-online.de", "magenta.de"],
        imap: ("secureimap.t-online.de", 993, false),
        smtp: ("securesmtp.t-online.de", 465, false),
        password: "E-mail password",
        page: Some((
            "Create e-mail password",
            "https://www.telekom.de/hilfe/apps-dienste/e-mail/programme/passwort-verwalten",
        )),
        before: Some("It needs its own e-mail password, not your Telekom password."),
    },
    Listed {
        name: "freenet",
        domains: &["freenet.de"],
        imap: ("mx.freenet.de", 993, false),
        smtp: ("mx.freenet.de", 587, true),
        ..PLAIN
    },
    Listed {
        name: "Posteo",
        domains: &[
            "posteo.de",
            "posteo.net",
            "posteo.at",
            "posteo.ch",
            "posteo.eu",
        ],
        imap: ("posteo.de", 993, false),
        smtp: ("posteo.de", 465, false),
        ..PLAIN
    },
    Listed {
        name: "mailbox.org",
        domains: &["mailbox.org"],
        imap: ("imap.mailbox.org", 993, false),
        smtp: ("smtp.mailbox.org", 465, false),
        ..PLAIN
    },
    Listed {
        name: "Vodafone",
        domains: &["vodafonemail.de", "vodafone.de", "arcor.de", "kabelmail.de"],
        imap: ("imap.vodafonemail.de", 993, false),
        smtp: ("smtp.vodafonemail.de", 465, false),
        ..PLAIN
    },
    Listed {
        name: "1&1",
        domains: &["online.de", "onlinehome.de"],
        imap: ("imap.1und1.de", 993, false),
        smtp: ("smtp.1und1.de", 465, false),
        ..PLAIN
    },
    Listed {
        name: "Zoho",
        domains: &["zoho.com", "zohomail.com"],
        imap: ("imap.zoho.com", 993, false),
        smtp: ("smtp.zoho.com", 465, false),
        before: Some("Switch on IMAP in Zoho Mail first. Free accounts may not have it."),
        ..PLAIN
    },
    Listed {
        name: "Zoho",
        domains: &["zoho.eu", "zohomail.eu"],
        imap: ("imap.zoho.eu", 993, false),
        smtp: ("smtp.zoho.eu", 465, false),
        before: Some("Switch on IMAP in Zoho Mail first. Free accounts may not have it."),
        ..PLAIN
    },
    Listed {
        name: "Proton",
        domains: &["proton.me", "protonmail.com", "protonmail.ch", "pm.me"],
        imap: (BRIDGE, 1143, true),
        smtp: (BRIDGE, 1025, true),
        password: "Bridge password",
        page: Some(("Get Proton Mail Bridge", "https://proton.me/mail/bridge")),
        before: Some("Start Proton Mail Bridge first. It shows the password to use here."),
    },
    Listed {
        name: "mail.de",
        domains: &["mail.de"],
        imap: ("imap.mail.de", 993, false),
        smtp: ("smtp.mail.de", 465, false),
        ..PLAIN
    },
];

pub(super) fn of(domain: &str) -> Option<&'static Listed> {
    LISTED.iter().find(|one| one.domains.contains(&domain))
}

/// The servers on the internet. Bridge has a certificate of its own, which the
/// user confirms.
pub(super) fn hosts() -> impl Iterator<Item = &'static str> {
    LISTED
        .iter()
        .flat_map(|one| [one.imap.0, one.smtp.0])
        .filter(|host| *host != BRIDGE)
}

impl Listed {
    pub(super) fn servers(&self) -> (ServerAddress, ServerAddress) {
        let one = |(host, port, starts_plain): Host| match starts_plain {
            true => ServerAddress {
                port,
                ..start_tls(host)
            },
            false => server(host, port),
        };
        (one(self.imap), one(self.smtp))
    }
}
