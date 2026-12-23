use super::messages::{address, mailbox, new};
use super::*;
use crate::protocol::{Settings, ThemeChoice};

#[test]
fn a_sender_is_known_after_the_first_mail() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    let ids = store
        .upsert_headers(inbox, &[new(2, "second"), new(1, "first")])
        .unwrap();
    assert!(store.is_known_sender(ids[0]).unwrap());
    assert!(!store.is_known_sender(ids[1]).unwrap());
}

#[test]
fn a_sender_the_user_wrote_to_is_known() {
    let (_dir, mut store, _, [inbox, _, sent, ..]) = mailbox();
    let mut mine = new(5, "Hello");
    mine.headers.from = vec![address("me@example.com")];
    mine.headers.bcc = vec![address("MIA@example.com")];
    store.upsert_headers(sent, &[mine]).unwrap();
    let ids = store.upsert_headers(inbox, &[new(1, "first")]).unwrap();
    assert!(store.is_known_sender(ids[0]).unwrap());
}

#[test]
fn a_known_name_with_a_new_address_stays_unknown() {
    let (_dir, mut store, _, [inbox, _, sent, ..]) = mailbox();
    let mut mine = new(9, "Hello");
    mine.headers.to = vec![address("mia@example.com")];
    store.upsert_headers(sent, &[mine]).unwrap();
    let fake = |n| {
        let mut fake = new(n, "Pay this");
        fake.headers.from = vec![address("Mia@evil.example")];
        fake
    };
    let ids = store.upsert_headers(inbox, &[fake(1), fake(2)]).unwrap();
    assert!(!store.is_known_sender(ids[0]).unwrap());
    assert!(!store.is_known_sender(ids[1]).unwrap());
}

#[test]
fn spam_makes_nobody_known() {
    let (_dir, mut store, _, [inbox, _, _, spam, _]) = mailbox();
    store.upsert_headers(spam, &[new(1, "win")]).unwrap();
    let ids = store.upsert_headers(inbox, &[new(2, "win")]).unwrap();
    assert!(!store.is_known_sender(ids[0]).unwrap());
}

#[test]
fn settings_survive_a_restart() {
    let (dir, store, ..) = mailbox();
    assert_eq!(store.settings().unwrap(), Settings::default());
    let changed = Settings {
        theme: ThemeChoice::Dark,
        ..Settings::default()
    };
    store.set_settings(&changed).unwrap();
    drop(store);
    let store = Store::open(&dir.path().join("mail.db"), &key(1)).unwrap();
    assert_eq!(store.settings().unwrap(), changed);
}
