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
