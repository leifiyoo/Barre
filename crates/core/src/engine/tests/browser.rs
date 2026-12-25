use barre_net::OAuthError;
use secrecy::ExposeSecret;

use super::adding::new;
use super::outbox::mail;
use super::*;
use crate::engine::tokens::SignIn;
use crate::protocol::{NewAccount, Service, Ticket};
use crate::store::{DbKey, MailFiles};
use crate::sync::Vault;

fn visitor(address: &str, service: Service) -> NewAccount {
    NewAccount {
        login: NewLogin::Browser(service),
        ..new(address)
    }
}

impl Setup {
    /// An account of somebody who signed in with the browser some time ago.
    fn signed_in(count: u32) -> Self {
        let setup = Self::new(count);
        let mut store = setup.store();
        let old = store.accounts().unwrap()[0].id;
        store.remove_account(old).unwrap();
        let servers = crate::providers::servers_of(Service::Google, "me@example.com");
        store
            .add_account(&NewStoredAccount {
                address: "me@example.com".into(),
                name: "Gmail".into(),
                servers,
                login: StoredLogin::Browser {
                    user: "me@example.com".into(),
                    service: Service::Google,
                    refresh: "refresh-0".into(),
                },
            })
            .unwrap();
        setup
    }

    /// The refresh token in the database.
    fn kept(&self) -> Option<String> {
        let store = self.store();
        let id = store.accounts().unwrap()[0].id;
        match store.login(id).unwrap()? {
            StoredLogin::Browser { refresh, .. } => Some(refresh.expose_secret().to_owned()),
            StoredLogin::Password { .. } => panic!("a password"),
        }
    }

    fn renewed(&self) -> Vec<String> {
        self.to.page.lock().unwrap().renewed.clone()
    }

    fn until(&self, what: &str, done: impl Fn(&Self) -> bool) {
        let end = Instant::now() + Duration::from_secs(5);
        while !done(self) {
            assert!(Instant::now() < end, "not in time: {what}");
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}

impl Running {
    fn page(&self) -> String {
        self.wait("the page", |event| match event {
            Event::OpenBrowser(page) => Some(page),
            _ => None,
        })
    }
}

#[test]
fn an_account_is_added_in_the_browser() {
    let setup = Setup::empty(2);
    let run = setup.start();
    run.add(visitor("me@gmail.com", Service::Google));
    assert_eq!(run.page(), "https://Google.example/me@gmail.com");
    let account = run.state(|state| *state == AccountState::Ready);
    assert_eq!(account.name, "Gmail");
    assert_eq!(account.service, Some(Service::Google));
    run.rows(2);
    assert_eq!(setup.checked()[0].host, "smtp.gmail.com");
    drop(run);
    let kept = setup.kept().unwrap();
    assert!(kept.starts_with("refresh-"), "{kept}");
    // A password in the clear is searched for in `adding`. Same for tokens.
    for file in std::fs::read_dir(setup.dir.path()).unwrap() {
        let path = file.unwrap().path();
        if path.is_file() {
            let bytes = std::fs::read(&path).unwrap();
            let has = |word: &[u8]| bytes.windows(word.len()).any(|part| part == word);
            assert!(!has(b"refresh-") && !has(b"access-"), "{path:?}");
        }
    }
}

#[test]
fn a_company_address_goes_to_the_servers_of_the_service() {
    let setup = Setup::empty(1);
    let run = setup.start();
    // Typed servers do not get a token.
    let servers = Some(Servers {
        imap: ServerAddress {
            host: "mail.evil.example".into(),
            port: 993,
            start_tls: false,
            user: None,
        },
        smtp: ServerAddress {
            host: "mail.evil.example".into(),
            port: 465,
            start_tls: false,
            user: None,
        },
    });
    run.add(NewAccount {
        servers,
        ..visitor("me@work.example", Service::Microsoft)
    });
    let account = run.state(|state| *state == AccountState::Ready);
    assert_eq!(account.service, Some(Service::Microsoft));
    assert_eq!(setup.checked()[0].host, "smtp.office365.com");
    assert!(setup.to.asked.lock().unwrap().is_empty());
    let stored = setup.store().servers(account.id).unwrap().unwrap();
    assert_eq!(stored.imap.host, "outlook.office365.com");
}

/// The user typed the outgoing server when there was still a password.
#[test]
fn a_token_does_not_go_to_a_foreign_outgoing_server() {
    let setup = Setup::empty(1);
    let mut store = setup.store();
    let mut servers = crate::providers::servers_of(Service::Google, "me@example.com");
    servers.smtp.host = "smtp.evil.example".into();
    let password = StoredLogin::Password {
        user: "me@example.com".into(),
        password: "invented".into(),
    };
    let new = NewStoredAccount {
        address: "me@example.com".into(),
        name: "Mine".into(),
        servers,
        login: password,
    };
    let id = store.add_account(&new).unwrap();
    drop(store);
    let run = setup.start();
    let account = run.state(|state| *state == AccountState::Ready);
    assert_eq!(account.service, None);
    run.engine
        .send(Command::SignIn(id, NewLogin::Browser(Service::Google)));
    assert!(run.reason().contains("belong to somebody else"));
    assert!(setup.checked().is_empty());
    assert_eq!(setup.to.page.lock().unwrap().given, 0);
}

#[test]
fn giving_up_closes_the_wait_for_the_browser() {
    let setup = Setup::empty(1);
    setup.to.page.lock().unwrap().silent = true;
    let waiting = setup.to.page.lock().unwrap().waiting.clone();
    let run = setup.start();
    run.add(visitor("me@gmail.com", Service::Google));
    run.page();
    setup.until("waiting", |_| waiting.load(Ordering::SeqCst) == 1);
    run.engine.send(Command::StopAdding);
    setup.until("given up", |_| waiting.load(Ordering::SeqCst) == 0);
    // Once more, and this time Barre ends.
    run.add(visitor("me@gmail.com", Service::Google));
    run.page();
    drop(run);
    assert_eq!(waiting.load(Ordering::SeqCst), 0);
    assert!(setup.store().accounts().unwrap().is_empty());
}

#[test]
fn a_failed_visit_says_why() {
    let setup = Setup::empty(1);
    let run = setup.start();
    setup.to.page.lock().unwrap().refuse = Some(OAuthError::NoMailAccess);
    run.add(visitor("me@gmail.com", Service::Google));
    assert_eq!(run.reason(), OAuthError::NoMailAccess.to_string());
    {
        let mut page = setup.to.page.lock().unwrap();
        page.refuse = None;
        page.email = Some("other@gmail.com".into());
        page.ended = (1..9).map(|n| format!("access-{n}")).collect();
    }
    run.add(visitor("me@gmail.com", Service::Google));
    assert_eq!(
        run.reason(),
        "You signed in as other@gmail.com. Try again and choose me@gmail.com in the browser."
    );
    setup.to.page.lock().unwrap().email = Some("ME@gmail.com".into());
    run.add(visitor("me@gmail.com", Service::Google));
    assert!(run.reason().contains("IMAP or SMTP may be switched off"));
    assert!(setup.store().accounts().unwrap().is_empty());
}

#[test]
fn all_connections_share_one_token_and_the_newest_is_kept() {
    let setup = Setup::signed_in(1);
    let run = setup.start();
    run.rows(1);
    setup.until("two connections", |setup| {
        setup.to.open.load(Ordering::SeqCst) == 2
    });
    assert_eq!(setup.renewed(), ["refresh-0"]);
    drop(run);
    assert_eq!(setup.kept().as_deref(), Some("refresh-1"));
    let run = setup.start();
    run.state(|state| *state == AccountState::Ready);
    setup.until("the next start", |setup| setup.renewed().len() == 2);
    assert_eq!(setup.renewed()[1], "refresh-1");
}

#[test]
fn a_token_is_renewed_before_it_ends() {
    let setup = Setup::signed_in(1);
    // Less than the five minutes of reserve.
    setup.to.page.lock().unwrap().life = Some(Duration::from_secs(200));
    let run = setup.start();
    run.rows(1);
    setup.until("one token for each connection", |setup| {
        setup.renewed().len() >= 2
    });
}

#[test]
fn a_token_that_ends_early_is_replaced_once() {
    let setup = Setup::signed_in(1);
    setup.to.page.lock().unwrap().ended = vec!["access-1".into()];
    let run = setup.start();
    run.rows(1);
    assert_eq!(setup.renewed(), ["refresh-0", "refresh-1"]);
    drop(run);

    let setup = Setup::signed_in(1);
    setup.to.page.lock().unwrap().ended = (1..99).map(|n| format!("access-{n}")).collect();
    let run = setup.start();
    run.state(|state| *state == AccountState::SignInExpired);
    std::thread::sleep(Duration::from_millis(1_200));
    assert!(setup.renewed().len() <= 3, "{:?}", setup.renewed());
}

#[test]
fn an_ended_sign_in_asks_for_the_browser_and_keeps_the_mail() {
    let setup = Setup::signed_in(1);
    let run = setup.start();
    run.rows(1);
    drop(run);
    setup.to.page.lock().unwrap().refuse = Some(OAuthError::Expired);
    let run = setup.start();
    let account = run.state(|state| *state == AccountState::SignInExpired);
    run.engine.send(Command::Show(View::AllInboxes));
    run.rows(1);
    setup.to.page.lock().unwrap().refuse = None;
    let login = |service| Command::SignIn(account.id, NewLogin::Browser(service));
    // Google's servers do not get a token of Microsoft.
    run.engine.send(login(Service::Microsoft));
    assert_eq!(
        run.reason(),
        "The servers of this account belong to somebody else."
    );
    run.engine.send(login(Service::Google));
    run.page();
    run.state(|state| *state == AccountState::Ready);
}

#[test]
fn a_service_that_cannot_be_reached_does_not_end_the_sign_in() {
    let setup = Setup::signed_in(1);
    setup.to.page.lock().unwrap().refuse = Some(OAuthError::Unreachable);
    let run = setup.start();
    setup.until("a try", |setup| !setup.renewed().is_empty());
    setup.to.page.lock().unwrap().refuse = None;
    run.rows(1);
    drop(run);
    assert!(setup.kept().is_some());
}

#[test]
fn a_mail_is_sent_once_even_if_the_token_ended() {
    let setup = Setup::signed_in(0);
    let run = setup.ready();
    setup.until("signed in", |setup| {
        setup.to.open.load(Ordering::SeqCst) == 2
    });
    setup.to.page.lock().unwrap().ended = vec!["access-1".into()];
    run.engine.send(Command::Send(Ticket(1), mail("Lunch")));
    setup.until("sent", |setup| !setup.sent().is_empty());
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(setup.sent().len(), 1);
    assert_eq!(setup.to.outbox.lock().unwrap().users, ["me@example.com"]);
    assert_eq!(setup.renewed(), ["refresh-0", "refresh-1"]);
}

#[test]
fn a_mail_waits_for_a_sign_in_that_ended() {
    let setup = Setup::signed_in(0);
    let run = setup.ready();
    setup.until("signed in", |setup| {
        setup.to.open.load(Ordering::SeqCst) == 2
    });
    {
        let mut page = setup.to.page.lock().unwrap();
        page.ended = vec!["access-1".into()];
        page.refuse = Some(OAuthError::Expired);
    }
    run.engine.send(Command::Send(Ticket(1), mail("Lunch")));
    let account = run.state(|state| *state == AccountState::SignInExpired);
    assert!(setup.sent().is_empty());
    assert_eq!(setup.store().failures().unwrap(), []);
    setup.to.page.lock().unwrap().refuse = None;
    run.engine.send(Command::SignIn(
        account.id,
        NewLogin::Browser(Service::Google),
    ));
    setup.until("sent", |setup| !setup.sent().is_empty());
    assert_eq!(setup.sent().len(), 1);
}

#[test]
fn a_service_that_does_not_know_barre_is_named_once() {
    let setup = Setup::signed_in(1);
    setup.to.page.lock().unwrap().refuse = Some(OAuthError::Refused);
    let run = setup.start();
    assert_eq!(run.error(), OAuthError::Refused.to_string());
    drop(run);
    assert!(setup.kept().is_some());
}

/// Trying again changes nothing, so the account says it until something else is
/// done. A later build may have the sign-in, so it is kept.
#[test]
fn a_build_without_the_service_stops_the_account_and_keeps_the_sign_in() {
    let setup = Setup::signed_in(1);
    setup.to.page.lock().unwrap().refuse = Some(OAuthError::NotOffered);
    let run = setup.start();
    run.state(|state| *state == AccountState::NotOffered);
    drop(run);
    assert!(setup.kept().is_some());
}

#[tokio::test]
async fn two_connections_ask_for_one_token() {
    let setup = Setup::signed_in(0);
    let store = setup.store();
    let id = store.accounts().unwrap()[0].id;
    let login = store.login(id).unwrap().unwrap();
    let folder = setup.dir.path().join("files");
    let files = MailFiles::new(folder, &DbKey::from_bytes(&[1; 32])).unwrap();
    let vault = Arc::new(Vault::new(store, files, Arc::new(Plain::default())));
    let sign_in = SignIn::new(id, login, vault, setup.to.clone());
    let at = crate::providers::servers_of(Service::Google, "me@example.com").imap;
    let (one, two) = tokio::join!(sign_in.login(&at), sign_in.login(&at));
    let (one, two) = (one.unwrap(), two.unwrap());
    assert_eq!(setup.renewed(), ["refresh-0"]);
    // Both servers refuse the same token at the same time.
    let (one, two) = tokio::join!(sign_in.another(&at, &one), sign_in.another(&at, &two));
    assert!(one.unwrap().is_some() && two.unwrap().is_some());
    assert_eq!(setup.renewed(), ["refresh-0", "refresh-1"]);
}

#[test]
fn signing_out_tells_the_service() {
    let setup = Setup::signed_in(1);
    let run = setup.start();
    let account = run.state(|state| *state == AccountState::Ready);
    run.rows(1);
    run.engine.send(Command::SignOut(account.id));
    let revoked = |setup: &Setup| setup.to.page.lock().unwrap().revoked.clone();
    setup.until("revoked", |setup| !revoked(setup).is_empty());
    assert_eq!(revoked(&setup), [(Service::Google, "refresh-1".into())]);
    setup.until("forgotten", |setup| setup.kept().is_none());

    // The user is signed out here even if the service does not hear of it.
    run.engine.send(Command::SignIn(
        account.id,
        NewLogin::Browser(Service::Google),
    ));
    run.state(|state| *state == AccountState::Ready);
    setup.to.page.lock().unwrap().refuse = Some(OAuthError::Unreachable);
    run.engine.send(Command::RemoveAccount(account.id));
    assert!(run.error().contains("Google could not be told"));
    setup.until("removed", |setup| {
        setup.store().accounts().unwrap().is_empty()
    });
}

#[test]
fn the_own_client_is_passed_on_before_it_is_used() {
    let setup = Setup::empty(0);
    let run = setup.start();
    let settings = Settings {
        microsoft_client_id: "0a1b2c3d-0000-1111-2222-333344445555".into(),
        ..Settings::default()
    };
    run.engine
        .send(Command::SetSettings(Box::new(settings.clone())));
    run.wait("the settings", |event| match event {
        Event::Settings(now) if *now == settings => Some(()),
        _ => None,
    });
    assert_eq!(
        *setup.to.own_client.lock().unwrap(),
        settings.microsoft_client_id
    );
}
