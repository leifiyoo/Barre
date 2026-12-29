//! What Barre knows about the large mail providers without asking anybody.

mod listed;

pub use listed::Listed;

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
    /// One that takes a password and needs nothing special.
    Listed(&'static Listed),
    Other,
}

/// Why there is no field for a password of Outlook or Microsoft 365. An app
/// password does not help: Microsoft takes OAuth only.
pub const NO_PASSWORDS_AT_MICROSOFT: &str = "Microsoft takes no passwords from mail apps, \
    not even app passwords. Sign in with Microsoft instead.";

/// Whether this can be the ID of an app at Microsoft: 32 hex digits in five
/// groups.
pub fn is_client_id(text: &str) -> bool {
    let groups: Vec<_> = text.split('-').collect();
    groups.iter().map(|group| group.len()).eq([8, 4, 4, 4, 12])
        && groups
            .iter()
            .all(|group| group.bytes().all(|byte| byte.is_ascii_hexdigit()))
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
            "yahoo" if anywhere && country != "co.jp" => Self::Yahoo,
            "ymail" | "rocketmail" | "myyahoo" if country == "com" => Self::Yahoo,
            "aol" if anywhere => Self::Aol,
            "aim" if country == "com" => Self::Aol,
            "fastmail" if anywhere => Self::Fastmail,
            "gmx" if anywhere || is_german(country) => Self::Gmx,
            "web" if country == "de" => Self::WebDe,
            _ => listed::of(&domain).map_or(Self::Other, Self::Listed),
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
            Self::Listed(entry) => entry.servers(before_at()),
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
            Self::Listed(entry) => entry.name,
            Self::Other => return None,
        })
    }

    /// What its password is called there.
    pub fn password_name(self) -> &'static str {
        match self {
            Self::Gmail | Self::ICloud | Self::Yahoo | Self::Aol | Self::Fastmail => "App password",
            Self::Listed(entry) => entry.password(),
            _ => "Password",
        }
    }

    /// The page to open before the first sign-in, and what its button says.
    pub fn password_page(self) -> Option<(&'static str, &'static str)> {
        let create = |page| Some(("Create app password", page));
        let switch_on = |page| Some(("Switch on IMAP", page));
        match self {
            Self::Gmail => create("https://myaccount.google.com/apppasswords"),
            Self::ICloud => create("https://account.apple.com/account/manage"),
            Self::Yahoo => create("https://login.yahoo.com/account/security"),
            Self::Aol => create("https://login.aol.com/myaccount/security"),
            Self::Fastmail => create("https://app.fastmail.com/settings/security"),
            Self::Gmx => switch_on("https://hilfe.gmx.net/pop-imap/einschalten.html"),
            Self::WebDe => switch_on("https://hilfe.web.de/pop-imap/einschalten.html"),
            Self::Listed(entry) => entry.page(),
            Self::Microsoft | Self::Other => None,
        }
    }

    /// What has to be done at the provider, or a sign-in fails.
    pub fn before_sign_in(self) -> Option<&'static str> {
        match self {
            Self::Gmail => Some("On Google's page, create an app password. Paste it here."),
            Self::ICloud => Some(
                "On Apple's page, open Sign-In and Security, then App-Specific Passwords. Paste \
                 the new one here.",
            ),
            Self::Yahoo => Some("On the account page, choose Create app password. Paste it here."),
            Self::Aol => Some("On the account page, choose Generate app password. Paste it here."),
            Self::Fastmail => Some("On Fastmail's page, choose New app password. Paste it here."),
            Self::Gmx | Self::WebDe => Some("Switch on IMAP on its website first."),
            Self::Listed(entry) => entry.before(),
            _ => None,
        }
    }

    /// When the server for receiving took the password and the one for sending
    /// does not, so that nobody types it again and again.
    pub fn refused_for_sending(self, host: &str) -> String {
        let who = self.name().unwrap_or(host);
        format!("{who} took this password for receiving, but not for sending.")
    }

    /// What to do after the server refused a password.
    pub fn password_refused(self) -> String {
        let Some(name) = self.name() else {
            return "The mail server did not accept the user name or password. Some providers \
                    want an app password here."
                .into();
        };
        // For an app password, the steps to create one are on screen already.
        if self.password_name() != "App password"
            && let Some(before) = self.before_sign_in()
        {
            return format!("{name} did not accept this password. {before}");
        }
        let hint = match self {
            Self::Listed(entry) if entry.password() != "App password" => "Check it.",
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
    .chain(listed::hosts().map(str::to_owned))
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
    } else if is_at("web.de") {
        &["web.de"]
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
mod tests;
