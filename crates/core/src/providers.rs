//! What Barre knows about the large mail providers without asking anybody.

use crate::protocol::{ServerAddress, Servers, Service};

/// Whose mailbox an address is, and how it signs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    Gmail,
    Microsoft,
    ICloud,
    Yahoo,
    Aol,
    Fastmail,
    Gmx,
    WebDe,
    Other,
}

/// Port 993 or 465, or 587 where the provider has no other.
const IMAP: u16 = 993;
const SMTP: u16 = 465;
const SMTP_START_TLS: u16 = 587;
const GMAIL_IMAP: &str = "imap.gmail.com";
const GMAIL_SMTP: &str = "smtp.gmail.com";
const OUTLOOK_IMAP: &str = "outlook.office365.com";
const OUTLOOK_SMTP: &str = "smtp-mail.outlook.com";
/// For work and school accounts at Microsoft.
const WORK_SMTP: &str = "smtp.office365.com";

impl Provider {
    /// Guesses by the domain. A company domain at Google or Microsoft counts as
    /// `Other`.
    pub fn of(address: &str) -> Self {
        let domain = domain_of(address);
        let (name, country) = domain.split_once('.').unwrap_or((&domain, ""));
        // `hotmail.de` and `yahoo.co.uk`, but not `outlook.mycompany.com`.
        let public = country.len() == 2
            || country.strip_prefix("co.").is_some_and(|c| c.len() == 2)
            || country.strip_prefix("com.").is_some_and(|c| c.len() == 2);
        let anywhere = country == "com" || public;
        match name {
            "gmail" | "googlemail" if country == "com" => Self::Gmail,
            "outlook" | "hotmail" | "live" | "msn" if anywhere => Self::Microsoft,
            "windowslive" if country == "com" => Self::Microsoft,
            "icloud" | "me" | "mac" if country == "com" => Self::ICloud,
            // Yahoo Japan is another company with other servers.
            "yahoo" if country == "co.jp" => Self::Other,
            "yahoo" if anywhere => Self::Yahoo,
            "ymail" | "rocketmail" | "myyahoo" if country == "com" => Self::Yahoo,
            "aol" if anywhere => Self::Aol,
            "aim" if country == "com" => Self::Aol,
            "fastmail" if anywhere => Self::Fastmail,
            "gmx" if anywhere || is_german(country) => Self::Gmx,
            "web" if country == "de" => Self::WebDe,
            _ => Self::Other,
        }
    }

    /// Who signs its users in with the browser.
    pub fn service(self) -> Option<Service> {
        match self {
            Self::Gmail => Some(Service::Google),
            Self::Microsoft => Some(Service::Microsoft),
            _ => None,
        }
    }

    /// `None` if Barre has to look for them.
    pub fn servers(self, address: &str) -> Option<Servers> {
        let imap = |host: &str| server(host, IMAP);
        let smtp = |host: &str| server(host, SMTP);
        let before_at = || Some(address.trim().rsplit_once('@')?.0.to_owned());
        let (imap, smtp) = match self {
            Self::Gmail => return Some(servers_of(Service::Google, address)),
            Self::Microsoft => return Some(servers_of(Service::Microsoft, address)),
            // It wants the name for receiving and the whole address for sending.
            Self::ICloud => (
                as_user(imap("imap.mail.me.com"), before_at()),
                start_tls("smtp.mail.me.com"),
            ),
            Self::Yahoo => (imap("imap.mail.yahoo.com"), smtp("smtp.mail.yahoo.com")),
            Self::Aol => (imap("imap.aol.com"), smtp("smtp.aol.com")),
            Self::Fastmail => (imap("imap.fastmail.com"), smtp("smtp.fastmail.com")),
            Self::Gmx => {
                let domain = domain_of(address);
                let country = domain.strip_prefix("gmx.").unwrap_or_default();
                match is_german(country) {
                    true => (imap("imap.gmx.net"), smtp("mail.gmx.net")),
                    false => (imap("imap.gmx.com"), smtp("mail.gmx.com")),
                }
            }
            Self::WebDe => (
                as_user(imap("imap.web.de"), before_at()),
                as_user(smtp("smtp.web.de"), before_at()),
            ),
            Self::Other => return None,
        };
        Some(Servers { imap, smtp })
    }

    /// What people call it. `None` for a provider that Barre does not know.
    pub fn name(self) -> Option<&'static str> {
        Some(match self {
            Self::Gmail => "Gmail",
            Self::Microsoft => "Outlook",
            Self::ICloud => "iCloud",
            Self::Yahoo => "Yahoo",
            Self::Aol => "AOL",
            Self::Fastmail => "Fastmail",
            Self::Gmx => "GMX",
            Self::WebDe => "WEB.DE",
            Self::Other => return None,
        })
    }

    /// Where the user creates an app password.
    pub fn app_password_page(self) -> Option<&'static str> {
        match self {
            Self::Gmail => Some("https://myaccount.google.com/apppasswords"),
            Self::ICloud => Some("https://account.apple.com/account/manage"),
            Self::Yahoo => Some("https://login.yahoo.com/account/security"),
            Self::Aol => Some("https://login.aol.com/account/security"),
            Self::Fastmail => Some("https://app.fastmail.com/settings/security"),
            Self::Microsoft | Self::Gmx | Self::WebDe | Self::Other => None,
        }
    }

    /// What to do after the server refused a password.
    pub fn password_refused(self) -> String {
        let Some(name) = self.name() else {
            return "The mail server did not accept the user name or password. Some providers \
                    want an app password here."
                .into();
        };
        let hint = match self {
            Self::Gmx | Self::WebDe => {
                "Check it, and switch on IMAP in the mail settings on its website."
            }
            Self::Microsoft => "It takes no passwords from mail apps. Sign in with Microsoft.",
            _ => "It wants an app password, not the one for its website.",
        };
        format!("{name} did not accept this password. {hint}")
    }
}

/// Where the mail of somebody is who signed in with the browser. The address can
/// be at a company domain.
pub fn servers_of(service: Service, address: &str) -> Servers {
    match service {
        Service::Google => Servers {
            imap: server(GMAIL_IMAP, IMAP),
            smtp: server(GMAIL_SMTP, SMTP),
        },
        Service::Microsoft => Servers {
            imap: server(OUTLOOK_IMAP, IMAP),
            smtp: start_tls(match Provider::of(address) {
                Provider::Microsoft => OUTLOOK_SMTP,
                _ => WORK_SMTP,
            }),
        },
    }
}

/// The service that both servers belong to.
pub fn service_of(servers: &Servers) -> Option<Service> {
    Service::ALL.into_iter().find(|service| {
        takes_token(*service, &servers.imap.host) && takes_token(*service, &servers.smtp.host)
    })
}

/// Whether a token of this service may be shown to the server.
pub fn takes_token(service: Service, host: &str) -> bool {
    let theirs: &[&str] = match service {
        Service::Google => &[GMAIL_IMAP, GMAIL_SMTP],
        Service::Microsoft => &[OUTLOOK_IMAP, OUTLOOK_SMTP, WORK_SMTP],
    };
    theirs.iter().any(|one| one.eq_ignore_ascii_case(host))
}

/// Whether the server belongs to one of these providers, whatever the address of
/// the user is. Such a server always has a good certificate.
pub fn is_theirs(host: &str) -> bool {
    let host = host.trim_end_matches('.');
    [
        "a@gmail.com",
        "a@outlook.com",
        "a@icloud.com",
        "a@yahoo.com",
        "a@aol.com",
        "a@fastmail.com",
        "a@gmx.de",
        "a@gmx.com",
        "a@web.de",
    ]
    .into_iter()
    .filter_map(|address| Provider::of(address).servers(address))
    .flat_map(|servers| [servers.imap.host, servers.smtp.host])
    .chain([WORK_SMTP.to_owned()])
    .any(|theirs| theirs.eq_ignore_ascii_case(host))
}

/// The names under which these providers sign their findings about a mail. For
/// others nothing is trusted, because the sender could have written it.
pub fn trusted_authserv(imap_host: &str) -> &'static [&'static str] {
    let host = imap_host.to_ascii_lowercase();
    let is_at = |name: &str| host == name || host.ends_with(&format!(".{name}"));
    if is_at("gmail.com") {
        &["mx.google.com"]
    } else if is_at("mail.me.com") {
        &[
            "dmarc.icloud.com",
            "dkim-verifier.icloud.com",
            "spf.icloud.com",
        ]
    } else {
        &[]
    }
}

pub(crate) fn domain_of(address: &str) -> String {
    let domain = address.rsplit('@').next().unwrap_or_default();
    domain.trim().to_lowercase()
}

/// GMX has one set of servers for these and one for all others.
fn is_german(country: &str) -> bool {
    matches!(
        country,
        "net" | "de" | "at" | "ch" | "eu" | "biz" | "org" | "info"
    )
}

fn server(host: &str, port: u16) -> ServerAddress {
    ServerAddress {
        host: host.to_owned(),
        port,
        start_tls: false,
        user: None,
    }
}

fn start_tls(host: &str) -> ServerAddress {
    ServerAddress {
        start_tls: true,
        ..server(host, SMTP_START_TLS)
    }
}

fn as_user(server: ServerAddress, user: Option<String>) -> ServerAddress {
    ServerAddress { user, ..server }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_domain_decides_whose_mailbox_it_is() {
        for (address, provider) in [
            ("robin@gmail.com", Provider::Gmail),
            ("Robin@GoogleMail.com ", Provider::Gmail),
            ("robin@hotmail.de", Provider::Microsoft),
            ("robin@live.co.uk", Provider::Microsoft),
            ("robin@icloud.com", Provider::ICloud),
            ("robin@me.com", Provider::ICloud),
            ("robin@mac.com", Provider::ICloud),
            ("robin@yahoo.com.br", Provider::Yahoo),
            ("robin@yahoo.co.jp", Provider::Other),
            ("robin@aol.com", Provider::Aol),
            ("robin@fastmail.fm", Provider::Fastmail),
            ("robin@gmx.net", Provider::Gmx),
            ("robin@gmx.co.uk", Provider::Gmx),
            ("robin@web.de", Provider::WebDe),
            ("robin@web.com", Provider::Other),
            ("robin@me.de", Provider::Other),
            ("robin@notgmail.com", Provider::Other),
            ("robin@gmail.com.example.net", Provider::Other),
            ("robin@outlook.mycompany.com", Provider::Other),
            ("robin", Provider::Other),
        ] {
            assert_eq!(Provider::of(address), provider, "{address}");
        }
    }

    #[test]
    fn known_providers_need_no_lookup() {
        for (address, imap, smtp) in [
            (
                "r@icloud.com",
                "imap.mail.me.com:993",
                "smtp.mail.me.com:587+",
            ),
            ("r@gmail.com", "imap.gmail.com:993", "smtp.gmail.com:465"),
            (
                "r@outlook.com",
                "outlook.office365.com:993",
                "smtp-mail.outlook.com:587+",
            ),
            (
                "r@yahoo.de",
                "imap.mail.yahoo.com:993",
                "smtp.mail.yahoo.com:465",
            ),
            ("r@aol.com", "imap.aol.com:993", "smtp.aol.com:465"),
            (
                "r@fastmail.com",
                "imap.fastmail.com:993",
                "smtp.fastmail.com:465",
            ),
            ("r@gmx.de", "imap.gmx.net:993", "mail.gmx.net:465"),
            ("r@gmx.com", "imap.gmx.com:993", "mail.gmx.com:465"),
            ("r@web.de", "imap.web.de:993", "smtp.web.de:465"),
        ] {
            let servers = Provider::of(address).servers(address).unwrap();
            let show = |one: &ServerAddress| {
                let plus = if one.start_tls { "+" } else { "" };
                format!("{}:{}{plus}", one.host, one.port)
            };
            assert_eq!(show(&servers.imap), imap, "{address}");
            assert_eq!(show(&servers.smtp), smtp, "{address}");
        }
        assert_eq!(Provider::Other.servers("r@example.com"), None);
    }

    #[test]
    fn some_providers_want_only_the_name_before_the_at() {
        let users = |address: &str| {
            let servers = Provider::of(address).servers(address).unwrap();
            (servers.imap.user, servers.smtp.user)
        };
        let name = || Some("robin.h".to_owned());
        assert_eq!(users("robin.h@me.com"), (name(), None));
        assert_eq!(users("robin.h@web.de"), (name(), name()));
        assert_eq!(users("robin.h@gmail.com"), (None, None));
    }

    #[test]
    fn a_refused_password_comes_with_a_hint() {
        assert!(Provider::ICloud.password_refused().contains("app password"));
        assert!(Provider::Gmx.password_refused().contains("IMAP"));
        assert!(Provider::Other.password_refused().contains("app password"));
    }

    #[test]
    fn login_checks_count_only_at_providers_that_sign_them() {
        assert_eq!(trusted_authserv("IMAP.gmail.com"), ["mx.google.com"]);
        assert_eq!(trusted_authserv("imap.mail.me.com").len(), 3);
        assert!(trusted_authserv("imap.mail.me.com.example").is_empty());
        assert!(trusted_authserv("notgmail.com").is_empty());
    }
}
