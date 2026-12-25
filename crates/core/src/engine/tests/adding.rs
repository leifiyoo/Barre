use barre_net::{Found, Security, UserName};

use super::*;
use crate::protocol::{NewAccount, NotAdded, PinnedCertificate, Service};
use crate::providers::NO_PASSWORDS_AT_MICROSOFT;

const PASSWORD: &str = "invented-Pa55word";

fn address(host: &str, port: u16) -> ServerAddress {
    ServerAddress {
        host: host.into(),
        port,
        start_tls: false,
        user: None,
    }
}

pub(super) fn new(address: &str) -> NewAccount {
    NewAccount {
        address: address.into(),
        login: NewLogin::Password(PASSWORD.into()),
        servers: None,
        pins: Vec::new(),
    }
}

#[test]
fn a_password_is_not_sent_to_microsoft() {
    let setup = Setup::empty(0);
    let run = setup.start();
    let mut typed = crate::providers::servers_of(Service::Microsoft, "me@work.example");
    typed.imap.user = None;
    run.engine.send(Command::AddAccount(NewAccount {
        servers: Some(typed),
        ..new("me@work.example")
    }));
    assert_eq!(run.reason(), NO_PASSWORDS_AT_MICROSOFT);
}

/// With servers that the user typed.
fn own_server() -> NewAccount {
    NewAccount {
        servers: Some(Servers {
            imap: address("mail.home.example", 993),
            smtp: address("mail.home.example", 465),
        }),
        ..new("me@home.example")
    }
}

impl Setup {
    /// A Barre that was never used, and a mailbox that holds `count` mails.
    pub(super) fn empty(count: u32) -> Self {
        let setup = Self::new(count);
        let store = setup.store();
        let id = store.accounts().unwrap()[0].id;
        store.remove_account(id).unwrap();
        setup
    }

    pub(super) fn checked(&self) -> Vec<Server> {
        self.to.outbox.lock().unwrap().checked.clone()
    }
}

impl Running {
    pub(super) fn add(&self, new: NewAccount) {
        self.engine.send(Command::AddAccount(new));
    }

    fn not_added(&self) -> NotAdded {
        self.wait("a refusal", |event| match event {
            Event::Notice(Notice::NotAdded(why)) => Some(why),
            _ => None,
        })
    }

    pub(super) fn reason(&self) -> String {
        match self.not_added() {
            NotAdded::Reason(reason) => reason,
            other => panic!("{other:?}"),
        }
    }
}

#[test]
fn both_servers_are_checked_before_an_account_is_stored() {
    let setup = Setup::empty(2);
    let run = setup.start();
    setup.refuse(Some(NetError::SignInRejected));
    run.add(new("me@icloud.com"));
    assert!(run.reason().contains("app password"));
    // A wrong password counts as one try at the provider.
    assert!(setup.checked().is_empty());
    setup.refuse(None);
    setup.to.outbox.lock().unwrap().refuse = Some(NetError::Unreachable.into());
    run.add(new("me@icloud.com"));
    assert_eq!(
        run.reason(),
        "smtp.mail.me.com: The mail server cannot be reached."
    );
    assert!(setup.store().accounts().unwrap().is_empty());
    setup.to.outbox.lock().unwrap().refuse = Some(NetError::SignInRejected.into());
    run.add(new("me@icloud.com"));
    assert_eq!(
        run.reason(),
        "iCloud took this password for receiving, but not for sending."
    );
    setup.to.outbox.lock().unwrap().refuse = None;
    run.add(new(" me@icloud.com "));
    let account = run.state(|state| *state == AccountState::Ready);
    assert_eq!(
        (&*account.name, &*account.address),
        ("iCloud", "me@icloud.com")
    );
    run.rows(2);
    // The two refusals and the account.
    assert_eq!(setup.checked().len(), 3);
    let users = setup.to.users.lock().unwrap().clone();
    assert!(users.iter().all(|user| user == "me"), "{users:?}");
    run.add(new("ME@icloud.com"));
    assert_eq!(run.reason(), "This account is already here.");
}

#[test]
fn the_password_is_only_in_the_encrypted_store() {
    let setup = Setup::empty(1);
    let run = setup.start();
    run.add(new("me@icloud.com"));
    let account = run.state(|state| *state == AccountState::Ready);
    drop(run);
    let StoredLogin::Password { password, .. } = setup.store().login(account.id).unwrap().unwrap()
    else {
        panic!("another kind of login");
    };
    use secrecy::ExposeSecret;
    assert_eq!(password.expose_secret(), PASSWORD);
    let mut folders = vec![setup.dir.path().to_owned()];
    let mut seen = 0;
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            seen += 1;
            let bytes = std::fs::read(&path).unwrap();
            let found = bytes
                .windows(PASSWORD.len())
                .any(|part| part == PASSWORD.as_bytes());
            assert!(!found, "{}", path.display());
        }
    }
    assert!(seen > 1);
}

#[test]
fn an_unknown_certificate_is_shown_and_used_only_after_a_yes() {
    let setup = Setup::empty(1);
    let run = setup.start();
    let unknown = NetError::BadCertificate {
        fingerprint: [7; 32],
    };
    setup.refuse(Some(unknown.clone()));
    run.add(own_server());
    let pin = PinnedCertificate {
        host: "mail.home.example".into(),
        port: 993,
        sha256: [7; 32],
    };
    assert_eq!(run.not_added(), NotAdded::Certificate(pin.clone()));
    // A large provider has a good one. Another means that somebody listens.
    run.add(new("me@icloud.com"));
    assert!(run.reason().contains("not trusted"));
    setup.refuse(None);
    setup.to.pins.lock().unwrap().clear();
    run.add(NewAccount {
        pins: vec![pin.clone()],
        ..own_server()
    });
    run.rows(1);
    let pins = setup.to.pins.lock().unwrap().clone();
    assert!(pins.iter().all(|pin| *pin == Some([7; 32])));
    assert_eq!(setup.checked()[0].pinned, None);
    drop(run);
    let settings = setup.store().settings().unwrap();
    assert_eq!(settings.pinned_certificates, [pin]);
}

#[test]
fn the_servers_of_an_unknown_domain_are_looked_up() {
    let setup = Setup::empty(1);
    let run = setup.start();
    run.add(new("me@Home.example"));
    assert_eq!(run.not_added(), NotAdded::NoServers("home.example".into()));
    // Nobody hears more than the domain.
    assert_eq!(*setup.to.asked.lock().unwrap(), ["home.example"]);
    let found = |port, security, user| Found {
        host: "mx.home.example".into(),
        port,
        security,
        user,
    };
    *setup.to.found.lock().unwrap() = Some(Discovered {
        imap: found(993, Security::Tls, UserName::LocalPart),
        smtp: found(587, Security::StartTls, UserName::Address),
    });
    run.add(new("me@home.example"));
    run.rows(1);
    assert_eq!(setup.to.users.lock().unwrap()[0], "me");
    let smtp = &setup.checked()[0];
    assert_eq!((smtp.port, smtp.security), (587, Security::StartTls));
}

#[test]
fn going_back_ends_the_check() {
    let setup = Setup::empty(1);
    setup.to.outbox.lock().unwrap().slow[0] = Duration::from_millis(300);
    let run = setup.start();
    run.add(new("me@icloud.com"));
    while setup.to.users.lock().unwrap().is_empty() {
        std::thread::sleep(Duration::from_millis(2));
    }
    run.engine.send(Command::StopAdding);
    std::thread::sleep(Duration::from_millis(600));
    drop(run);
    assert!(setup.store().accounts().unwrap().is_empty());
}

#[test]
fn a_wrong_password_is_not_stored_when_signing_in_again() {
    let setup = Setup::new(1);
    let run = setup.start();
    let id = run.state(|state| *state == AccountState::Ready).id;
    run.engine.send(Command::SignOut(id));
    run.state(|state| *state == AccountState::SignInExpired);
    setup.refuse(Some(NetError::SignInRejected));
    let login = || NewLogin::Password("another".into());
    run.engine.send(Command::SignIn(id, login()));
    assert!(run.reason().contains("did not accept"));
    assert!(setup.store().login(id).unwrap().is_none());
    // The account then waits until the user compared the certificates.
    setup.refuse(Some(NetError::CertificateChanged {
        fingerprint: [7; 32],
    }));
    run.engine.send(Command::SignIn(id, login()));
    assert!(run.reason().contains("has changed"));
    run.state(|state| matches!(state, AccountState::CertificateChanged { .. }));
}

#[test]
fn removing_an_account_leaves_nothing_of_it() {
    let setup = Setup::new(2);
    let run = setup.start();
    run.rows(2);
    let old = PinnedCertificate {
        host: "mail.example.com".into(),
        port: 993,
        sha256: [7; 32],
    };
    let new_pin = PinnedCertificate {
        host: "mail.home.example".into(),
        port: 993,
        sha256: [8; 32],
    };
    run.engine.send(Command::SetSettings(Box::new(Settings {
        pinned_certificates: vec![old.clone()],
        ..Settings::default()
    })));
    run.add(NewAccount {
        pins: vec![new_pin.clone()],
        ..own_server()
    });
    let id = run.wait("the new account", |event| match event {
        Event::Accounts(all) => all.iter().find(|one| one.id.0 > 1).map(|one| one.id),
        _ => None,
    });
    run.engine.send(Command::Show(View::AllInboxes));
    run.rows(4);
    run.engine.send(Command::RemoveAccount(id));
    run.rows(2);
    drop(run);
    let store = setup.store();
    assert!(store.login(id).unwrap().is_none());
    assert!(store.servers(id).unwrap().is_none());
    // The other account still needs its own.
    assert_eq!(store.settings().unwrap().pinned_certificates, [old]);
}

/// A company domain at Google is looked up, but the server is Google's.
#[test]
fn a_server_of_a_large_provider_is_never_accepted_with_another_certificate() {
    let setup = Setup::empty(1);
    let run = setup.start();
    setup.refuse(Some(NetError::BadCertificate {
        fingerprint: [7; 32],
    }));
    let found = |host: &str, port| Found {
        host: host.into(),
        port,
        security: Security::Tls,
        user: UserName::Address,
    };
    *setup.to.found.lock().unwrap() = Some(Discovered {
        imap: found("IMAP.gmail.com.", 993),
        smtp: found("smtp.gmail.com", 465),
    });
    run.add(new("me@home.example"));
    assert!(run.reason().contains("not trusted"));
    let mut typed = own_server();
    if let Some(servers) = &mut typed.servers {
        servers.imap.host = "imap.mail.me.com".into();
    }
    run.add(typed);
    assert!(run.reason().contains("not trusted"));
}
