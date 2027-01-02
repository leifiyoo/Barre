use barre_net::RemoteFolder;
use secrecy::{ExposeSecret, SecretString};
use tempfile::TempDir;

use super::*;
use crate::protocol::{
    Account, AccountId, AccountState, KeepOffline, Role, ServerAddress, Servers, Service,
};

pub(super) fn store() -> (TempDir, Store) {
    let (dir, path) = place();
    let store = Store::open(&path, &key(1)).unwrap();
    (dir, store)
}

pub(super) fn add(store: &mut Store, address: &str) -> AccountId {
    store.add_account(&new_account(address)).unwrap()
}

fn new_account(address: &str) -> NewStoredAccount {
    let server = |host: &str| ServerAddress {
        host: host.into(),
        port: 993,
        start_tls: false,
        user: None,
    };
    NewStoredAccount {
        address: address.into(),
        name: address.into(),
        servers: Servers {
            imap: server("imap.example.com"),
            smtp: server("smtp.example.com"),
        },
        login: password("first"),
    }
}

fn password(password: &str) -> StoredLogin {
    StoredLogin::Password {
        user: "mia@example.com".into(),
        password: SecretString::from(password),
    }
}

pub(super) fn remote(path: &str, role: Option<barre_net::Role>) -> RemoteFolder {
    RemoteFolder {
        path: path.into(),
        name: path.to_lowercase(),
        role,
    }
}

#[test]
fn an_account_is_kept_as_it_was_changed() {
    let (dir, mut store) = store();
    let id = add(&mut store, "mia@example.com");
    let account = store.accounts().unwrap().remove(0);
    assert_eq!(account.address, "mia@example.com");
    assert_eq!(account.state, AccountState::FirstSync);
    let changed = Account {
        name: "Work".into(),
        sender_name: "Mia Berger".into(),
        signature: "<b>Mia</b>".into(),
        logo: Some(vec![1, 2, 3]),
        logo_width: Some(120),
        aliases: vec!["m@example.com".into()],
        keep_offline: KeepOffline::Month,
        only_here: 0,
        service: None,
        notify: false,
        state: AccountState::Ready,
        ..account
    };
    store.update_account(&changed).unwrap();
    store.set_synced(id).unwrap();
    drop(store);
    let store = Store::open(&dir.path().join("mail.db"), &key(1)).unwrap();
    assert_eq!(store.accounts().unwrap(), [changed]);
    assert_eq!(
        store.servers(id).unwrap().unwrap().imap.host,
        "imap.example.com"
    );
}

#[test]
fn a_failed_login_write_does_not_leave_an_account() {
    let (_dir, mut store) = store();
    store
        .db
        .execute_batch(
            "CREATE TEMP TRIGGER fail_login BEFORE INSERT ON login BEGIN
            SELECT RAISE(ABORT, 'test write failure'); END",
        )
        .unwrap();
    assert!(store.add_account(&new_account("mia@example.com")).is_err());
    assert!(store.accounts().unwrap().is_empty());
}

#[test]
fn the_login_can_be_replaced_and_forgotten() {
    let (_dir, mut store) = store();
    let id = add(&mut store, "mia@example.com");
    store.set_login(id, Some(&password("second"))).unwrap();
    let Some(StoredLogin::Password { password, .. }) = store.login(id).unwrap() else {
        panic!("the login is gone");
    };
    assert_eq!(password.expose_secret(), "second");
    store.set_login(id, None).unwrap();
    assert!(store.login(id).unwrap().is_none());
    assert_eq!(store.accounts().unwrap().len(), 1);
}

#[test]
fn an_unknown_login_kind_is_not_used_as_a_password() {
    let (_dir, mut store) = store();
    let id = add(&mut store, "mia@example.com");
    store
        .db
        .execute(
            "UPDATE login SET kind = 'unrecognized' WHERE account = ?1",
            [id.0],
        )
        .unwrap();
    assert!(matches!(store.login(id), Err(StoreError::Database(_))));
}

#[test]
fn folders_follow_the_server_and_keep_their_state() {
    let (_dir, mut store) = store();
    let id = add(&mut store, "mia@example.com");
    let inbox = remote("INBOX", Some(barre_net::Role::Inbox));
    store
        .set_folders(id, &[remote("Old", None), inbox.clone()])
        .unwrap();
    let place = store.places(id).unwrap().remove(1);
    assert_eq!(place.role, Some(Role::Inbox));
    let state = SyncState {
        uid_validity: 5,
        uid_next: 90,
        modseq: Some(1 << 40),
    };
    store.set_sync_state(place.id, state).unwrap();

    store
        .set_folders(id, &[remote("Bills", None), inbox])
        .unwrap();
    let names: Vec<_> = store.folders(id).unwrap();
    let names: Vec<_> = names.iter().map(|folder| folder.name.as_str()).collect();
    assert_eq!(names, ["inbox", "bills"]);
    assert_eq!(store.sync_state(place.id).unwrap(), state);
    assert_eq!(store.place(place.id).unwrap(), Some(place));
}

#[test]
fn a_newer_token_does_not_undo_a_sign_out() {
    let (_dir, mut store) = store();
    let id = add(&mut store, "mia@example.com");
    let browser = |refresh: &str| StoredLogin::Browser {
        user: "mia@example.com".into(),
        service: Service::Google,
        refresh: refresh.into(),
    };
    let refresh = |store: &Store| match store.login(id).unwrap() {
        Some(StoredLogin::Browser {
            service: Service::Google,
            refresh,
            ..
        }) => Some(refresh.expose_secret().to_owned()),
        None => None,
        _ => panic!("another kind of login"),
    };
    store.set_login(id, Some(&browser("one"))).unwrap();
    store.renew_login(id, &"one".into(), &"two".into()).unwrap();
    assert_eq!(refresh(&store).as_deref(), Some("two"));
    // Meanwhile the user signed in again, or out.
    store
        .renew_login(id, &"one".into(), &"three".into())
        .unwrap();
    assert_eq!(refresh(&store).as_deref(), Some("two"));
    store.set_login(id, None).unwrap();
    store
        .renew_login(id, &"two".into(), &"three".into())
        .unwrap();
    assert_eq!(refresh(&store), None);
}
