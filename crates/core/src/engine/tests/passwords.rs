//! What people paste as the password, and the name that goes with it.

use secrecy::ExposeSecret;

use super::adding::new;
use super::*;
use crate::protocol::NewAccount;

/// Only this one opens the mailbox.
const APP_PASSWORD: &str = "abcd-efgh-ijkl-mnop";

fn pasted(password: &str) -> NewAccount {
    NewAccount {
        login: NewLogin::Password(password.into()),
        ..new("me@icloud.com")
    }
}

fn stored(setup: &Setup, id: crate::protocol::AccountId) -> String {
    match setup.store().login(id).unwrap().unwrap() {
        StoredLogin::Password { password, .. } => password.expose_secret().to_owned(),
        StoredLogin::Browser { .. } => panic!("another kind of login"),
    }
}

#[test]
fn spaces_around_an_app_password_are_left_out() {
    for around in [" ", "\n", "\u{a0}", "\u{200b}"] {
        let setup = Setup::empty(1);
        *setup.to.password.lock().unwrap() = Some(APP_PASSWORD.into());
        let run = setup.start();
        run.add(pasted(&format!("{APP_PASSWORD}{around}")));
        let account = run.state(|state| *state == AccountState::Ready);
        drop(run);
        assert_eq!(stored(&setup, account.id), APP_PASSWORD);
    }
}

#[test]
fn a_password_that_may_hold_spaces_is_not_changed() {
    let setup = Setup::new(1);
    let run = setup.start();
    let id = run.state(|state| *state == AccountState::Ready).id;
    run.engine.send(Command::SignOut(id));
    run.state(|state| *state == AccountState::SignInExpired);
    run.engine.send(Command::SignIn(
        id,
        NewLogin::Password(" two words ".into()),
    ));
    run.state(|state| *state == AccountState::Ready);
    drop(run);
    assert_eq!(stored(&setup, id), " two words ");
}

/// Apple tells people to try both.
#[test]
fn icloud_gets_the_whole_address_if_it_does_not_take_the_name() {
    let setup = Setup::empty(1);
    setup.to.strangers.lock().unwrap().push("me".into());
    let run = setup.start();
    run.add(pasted(APP_PASSWORD));
    let account = run.state(|state| *state == AccountState::Ready);
    drop(run);
    let servers = setup.store().servers(account.id).unwrap().unwrap();
    assert_eq!(servers.imap.user, None);
    let users = setup.to.users.lock().unwrap();
    assert!(users.iter().all(|user| user == "me@icloud.com"));
}

#[test]
fn the_name_stays_if_icloud_takes_it() {
    let setup = Setup::empty(1);
    let run = setup.start();
    run.add(pasted(APP_PASSWORD));
    let account = run.state(|state| *state == AccountState::Ready);
    drop(run);
    let servers = setup.store().servers(account.id).unwrap().unwrap();
    assert_eq!(servers.imap.user.as_deref(), Some("me"));
}
