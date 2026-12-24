use barre_core::protocol::{ServerAddress, Servers};
use barre_core::providers::Provider;

/// The button that opens the provider's own sign-in page.
pub fn browser_sign_in(provider: Provider) -> Option<&'static str> {
    match provider {
        Provider::Gmail => Some("Sign in with Google"),
        Provider::Microsoft => Some("Sign in with Microsoft"),
        _ => None,
    }
}

/// What the user typed about one server.
pub struct Typed<'a> {
    pub host: &'a str,
    pub port: &'a str,
    pub start_tls: bool,
}

/// Checks both servers. The error names the field. Without a user name, it is
/// the address.
pub fn read_servers(imap: &Typed, smtp: &Typed, user: &str) -> Result<Servers, String> {
    let user = user.trim();
    let user = (!user.is_empty()).then(|| user.to_owned());
    let read = |name, typed| {
        read_server(name, typed).map(|server| ServerAddress {
            user: user.clone(),
            ..server
        })
    };
    Ok(Servers {
        imap: read("incoming", imap)?,
        smtp: read("outgoing", smtp)?,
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
        user: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn servers_need_a_name_and_a_port() {
        let typed = |host, port| Typed {
            host,
            port,
            start_tls: false,
        };
        let good = typed("mail.example.com", " 993 ");
        let servers = read_servers(&good, &good, " ").unwrap();
        assert_eq!(
            (servers.imap.host.as_str(), servers.imap.port),
            ("mail.example.com", 993)
        );
        assert_eq!(servers.imap.user, None);
        let servers = read_servers(&good, &good, " robin ").unwrap();
        assert_eq!(servers.imap.user.as_deref(), Some("robin"));
        assert_eq!(servers.smtp.user, servers.imap.user);
        // Proton Bridge runs on this computer.
        assert!(read_servers(&typed("127.0.0.1", "1143"), &good, "").is_ok());
        for host in [
            "",
            "mail example.com",
            "mail.example.com/x",
            "a..b",
            "a\r\nb",
        ] {
            let error = read_servers(&typed(host, "993"), &good, "").unwrap_err();
            assert!(error.contains("incoming"), "{host:?}");
        }
        for port in ["", "0", "65536", "imap"] {
            let error = read_servers(&good, &typed("a.example", port), "").unwrap_err();
            assert!(error.contains("outgoing port"), "{port:?}");
        }
    }
}
