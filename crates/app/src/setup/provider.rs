use barre_core::protocol::{ServerAddress, Servers};

/// How an address signs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    Gmail,
    Microsoft,
    ICloud,
    Yahoo,
    Fastmail,
    Other,
}

impl Provider {
    /// Guesses by the domain. A company domain at Google or Microsoft counts as
    /// `Other` until the engine has looked it up.
    pub fn of(address: &str) -> Self {
        let domain = address.rsplit('@').next().unwrap_or_default();
        let domain = domain.trim().to_lowercase();
        let (name, country) = domain.split_once('.').unwrap_or((&domain, ""));
        // `hotmail.de` and `yahoo.co.uk`, but not `outlook.mycompany.com`.
        let public = matches!(country, "com" | "co.uk" | "com.au" | "com.br" | "co.jp")
            || country.len() == 2;
        match name {
            "gmail" | "googlemail" if country == "com" => Self::Gmail,
            "outlook" | "hotmail" | "live" | "msn" if public => Self::Microsoft,
            "icloud" | "me" | "mac" if country == "com" => Self::ICloud,
            "yahoo" | "ymail" | "aol" if public => Self::Yahoo,
            "fastmail" if public => Self::Fastmail,
            _ => Self::Other,
        }
    }

    /// The button that opens the provider's own sign-in page.
    pub fn browser_sign_in(self) -> Option<&'static str> {
        match self {
            Self::Gmail => Some("Sign in with Google"),
            Self::Microsoft => Some("Sign in with Microsoft"),
            _ => None,
        }
    }

    /// Where the user creates an app password.
    pub fn app_password_page(self) -> Option<&'static str> {
        match self {
            Self::Gmail => Some("https://myaccount.google.com/apppasswords"),
            Self::ICloud => Some("https://account.apple.com/account/manage"),
            Self::Yahoo => Some("https://login.yahoo.com/account/security"),
            Self::Fastmail => Some("https://app.fastmail.com/settings/security"),
            Self::Microsoft | Self::Other => None,
        }
    }
}

/// What the user typed about one server.
pub struct Typed<'a> {
    pub host: &'a str,
    pub port: &'a str,
    pub start_tls: bool,
}

/// Checks both servers. The error names the field.
pub fn read_servers(imap: &Typed, smtp: &Typed) -> Result<Servers, String> {
    Ok(Servers {
        imap: read_server("incoming", imap)?,
        smtp: read_server("outgoing", smtp)?,
    })
}

fn read_server(name: &str, typed: &Typed) -> Result<ServerAddress, String> {
    let host = typed.host.trim();
    let part = |label: &str| {
        !label.is_empty()
            && label
                .chars()
                .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
    };
    if !host.trim_end_matches('.').split('.').all(part) {
        return Err(format!(
            "The {name} server needs a name like mail.example.com."
        ));
    }
    let port = typed.port.trim().parse::<u16>().ok();
    let port = port.filter(|port| *port > 0);
    Ok(ServerAddress {
        host: host.to_owned(),
        port: port.ok_or_else(|| format!("The {name} port is a number up to 65535."))?,
        start_tls: typed.start_tls,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_domain_decides_how_to_sign_in() {
        for (address, provider) in [
            ("robin@gmail.com", Provider::Gmail),
            ("Robin@GoogleMail.com ", Provider::Gmail),
            ("robin@hotmail.de", Provider::Microsoft),
            ("robin@live.co.uk", Provider::Microsoft),
            ("robin@me.com", Provider::ICloud),
            ("robin@yahoo.co.jp", Provider::Yahoo),
            ("robin@fastmail.fm", Provider::Fastmail),
            ("robin@notgmail.com", Provider::Other),
            ("robin@gmail.com.example.net", Provider::Other),
            ("robin@outlook.mycompany.com", Provider::Other),
            ("robin", Provider::Other),
        ] {
            assert_eq!(Provider::of(address), provider, "{address}");
        }
    }

    #[test]
    fn servers_need_a_name_and_a_port() {
        let typed = |host, port| Typed {
            host,
            port,
            start_tls: false,
        };
        let good = typed("mail.example.com", " 993 ");
        let servers = read_servers(&good, &good).unwrap();
        assert_eq!(
            (servers.imap.host.as_str(), servers.imap.port),
            ("mail.example.com", 993)
        );
        // Proton Bridge runs on this computer.
        assert!(read_servers(&typed("127.0.0.1", "1143"), &good).is_ok());
        for host in [
            "",
            "mail example.com",
            "mail.example.com/x",
            "a..b",
            "a\r\nb",
        ] {
            let error = read_servers(&typed(host, "993"), &good).unwrap_err();
            assert!(error.contains("incoming"), "{host:?}");
        }
        for port in ["", "0", "65536", "imap"] {
            let error = read_servers(&good, &typed("a.example", port)).unwrap_err();
            assert!(error.contains("outgoing port"), "{port:?}");
        }
    }
}
