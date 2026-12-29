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
    assert_eq!(users("robin.h@uol.com.br"), (name(), name()));
    assert_eq!(users("robin.h@libero.it"), (None, None));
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
    assert_eq!(trusted_authserv("imap.web.de"), ["web.de"]);
    assert!(trusted_authserv("imap.web.de.example").is_empty());
    assert!(trusted_authserv("imap.mail.me.com.example").is_empty());
    assert!(trusted_authserv("notgmail.com").is_empty());
}

#[test]
fn listed_providers_need_no_lookup_either() {
    for (address, name, imap, smtp) in [
        (
            "r@t-online.de",
            "T-Online",
            "secureimap.t-online.de:993",
            "securesmtp.t-online.de:465",
        ),
        (
            "r@magenta.de",
            "T-Online",
            "secureimap.t-online.de:993",
            "securesmtp.t-online.de:465",
        ),
        (
            "r@freenet.de",
            "freenet",
            "mx.freenet.de:993",
            "mx.freenet.de:587+",
        ),
        ("R@Posteo.de", "Posteo", "posteo.de:993", "posteo.de:465"),
        (
            "r@arcor.de",
            "Vodafone Deutschland, Arcor",
            "imap.vodafonemail.de:993",
            "smtp.vodafonemail.de:465",
        ),
        ("r@zoho.eu", "Zoho", "imap.zoho.eu:993", "smtp.zoho.eu:465"),
        ("r@pm.me", "Proton", "127.0.0.1:1143+", "127.0.0.1:1025+"),
        (
            "r@yahoo.co.jp",
            "Yahoo! JAPAN",
            "imap.mail.yahoo.co.jp:993",
            "smtp.mail.yahoo.co.jp:465",
        ),
        (
            "r@alice.it",
            "TIM, Alice, Tin.it",
            "in.alice.it:143+",
            "out.alice.it:587+",
        ),
        (
            "r@cfl.rr.com",
            "Spectrum, Charter",
            "mail.brighthouse.com:993",
            "mail.brighthouse.com:587+",
        ),
        (
            "r@online.nl",
            "Online.nl",
            "imap.online.nl:143+",
            "smtp.online.nl:587+",
        ),
        (
            "r@cgocable.ca",
            "Cogeco",
            "imap.cgocable.ca:993",
            "smtp.cgocable.ca:587+",
        ),
        (
            "r@nycap.rr.com",
            "Spectrum, Charter",
            "mail.twc.com:993",
            "mail.twc.com:587+",
        ),
    ] {
        let provider = Provider::of(address);
        assert_eq!(provider.name(), Some(name), "{address}");
        let servers = provider.servers(address).unwrap();
        let show = |one: &ServerAddress| {
            let plus = if one.start_tls { "+" } else { "" };
            format!("{}:{}{plus}", one.host, one.port)
        };
        assert_eq!(show(&servers.imap), imap, "{address}");
        assert_eq!(show(&servers.smtp), smtp, "{address}");
    }
    assert_eq!(Provider::of("r@t-online.de.example.net"), Provider::Other);
}

#[test]
fn only_bridge_may_show_a_certificate_of_its_own() {
    assert!(is_theirs("secureimap.t-online.de"));
    assert!(is_theirs("MX.freenet.de."));
    assert!(!is_theirs("127.0.0.1"));
}

#[test]
fn a_refused_password_names_what_is_missing() {
    let text = Provider::of("r@t-online.de").password_refused();
    assert!(text.starts_with("T-Online") && text.contains("e-mail password"));
    assert!(
        Provider::of("r@libero.it")
            .password_refused()
            .contains("Check it.")
    );
    let text = Provider::of("r@qq.com").password_refused();
    assert!(text.starts_with("QQ Mail") && text.contains("app password"));
}

#[test]
fn a_client_id_has_one_shape() {
    assert!(is_client_id("0a1B2c3d-0000-1111-2222-333344445555"));
    for wrong in [
        "",
        "secret",
        "0a1b2c3d000011112222333344445555",
        "0a1b2c3d-0000-1111-2222-33334444555g",
    ] {
        assert!(!is_client_id(wrong), "{wrong}");
    }
}
