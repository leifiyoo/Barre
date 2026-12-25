use barre_mime::Address;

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
    for (at, name) in [
        "Mia",
        "M\u{200B}IA",
        "Mi\u{3164}a",
        // Cyrillic letters.
        "М\u{456}\u{430}",
        // A small L.
        "Mla",
        "mia@example.com",
        "Support <mia＠example.com>",
        "m\u{456}a@example.com (Mia)",
        "mia @ example.com",
        "mia|mia@example.com|",
    ]
    .iter()
    .enumerate()
    {
        let fake = |n| {
            let mut fake = new(n, "Pay this");
            fake.headers.from = vec![Address {
                name: Some((*name).into()),
                email: format!("x{at}@evil.example"),
            }];
            fake
        };
        let n = 10 * at as u32 + 1;
        let ids = store
            .upsert_headers(inbox, &[fake(n), fake(n + 1)])
            .unwrap();
        assert!(!store.is_known_sender(ids[0]).unwrap(), "{name}");
        assert!(!store.is_known_sender(ids[1]).unwrap(), "{name}");
    }
}

#[test]
fn an_address_that_looks_like_a_known_one_stays_unknown() {
    let (_dir, mut store, _, [inbox, _, sent, ..]) = mailbox();
    let mut mine = new(9, "Hello");
    mine.headers.to = vec![address("mia@example.com")];
    store.upsert_headers(sent, &[mine]).unwrap();
    let fake = |n| {
        let mut fake = new(n, "Pay this");
        fake.headers.from = vec![Address {
            name: Some("Accounting".into()),
            email: "mia@examp\u{406}e.com".into(),
        }];
        fake
    };
    let ids = store.upsert_headers(inbox, &[fake(1), fake(2)]).unwrap();
    assert!(!store.is_known_sender(ids[1]).unwrap());
}

/// Everybody without an address would be the same person.
#[test]
fn a_mail_without_a_sender_is_never_known() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    let nobody = |n| {
        let mut nobody = new(n, "Pay this");
        nobody.headers.from.clear();
        nobody
    };
    let ids = store
        .upsert_headers(inbox, &[nobody(1), nobody(2)])
        .unwrap();
    assert!(!store.is_known_sender(ids[1]).unwrap());
}

/// Gmail lists a sent mail in "All mail" too, and that may be read first.
#[test]
fn a_sent_mail_known_from_another_folder_still_tells_its_recipients() {
    let (_dir, mut store, _, [_, archive, sent, ..]) = mailbox();
    let mut mine = new(9, "Hello");
    mine.headers.to = vec![address("mia@example.com")];
    store.upsert_headers(archive, &[mine.clone()]).unwrap();
    let there = [(9, mine.flags, mine.key)];
    assert_eq!(store.place_known(sent, &there).unwrap(), [9]);
    store.upsert_headers(sent, &[mine]).unwrap();
    assert_eq!(store.place_known(sent, &there).unwrap(), [0; 0]);
}

#[test]
fn spam_and_deleted_mail_make_nobody_known() {
    let (_dir, mut store, _, [inbox, _, _, spam, _]) = mailbox();
    store.upsert_headers(spam, &[new(1, "win")]).unwrap();
    let mut deleted = new(0, "win");
    deleted.flags.deleted = true;
    store.upsert_headers(inbox, &[deleted]).unwrap();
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

#[test]
fn people_are_suggested_by_how_often_they_were_written_to() {
    let (_dir, mut store, _, [_, _, sent, ..]) = mailbox();
    let mut mails = Vec::new();
    for (uid, (name, email)) in [
        ("Mia Berger", "mb@example.com"),
        ("", "mia@example.com"),
        ("Mia", "mia@example.com"),
        ("Jonas Mianik", "jonas@example.com"),
        ("Damian", "damian@example.com"),
        ("100%", "percent@example.com"),
    ]
    .into_iter()
    .enumerate()
    {
        let mut mail = new(uid as u32 + 1, "Hello");
        mail.headers.to = vec![barre_mime::Address {
            name: (!name.is_empty()).then(|| name.to_owned()),
            ..address(email)
        }];
        mails.push(mail);
    }
    store.upsert_headers(sent, &mails).unwrap();
    let like = |words: &str| -> Vec<String> {
        let people = store.people_like(words).unwrap();
        people.into_iter().map(|one| one.email).collect()
    };
    assert_eq!(
        like("MIA"),
        ["mia@example.com", "jonas@example.com", "mb@example.com"]
    );
    assert_eq!(like("mia b"), ["mb@example.com"]);
    assert_eq!(like("%"), [""; 0]);
    assert_eq!(like(" "), [""; 0]);
    // The name is kept, even if one mail had none.
    assert_eq!(
        store.people_like("mia@").unwrap()[0].name.as_deref(),
        Some("Mia")
    );
}

#[test]
fn people_who_wrote_are_suggested_after_those_written_to() {
    let (_dir, mut store, _, [inbox, _, sent, spam, _]) = mailbox();
    let from = |uid: u32, email: &str| {
        let mut mail = new(uid, "Hello");
        mail.headers.from = vec![address(email)];
        mail
    };
    let mails = [
        from(1, "nora@example.com"),
        from(2, "noreply@nora.example.com"),
    ];
    store.upsert_headers(inbox, &mails).unwrap();
    store
        .upsert_headers(spam, &[from(3, "norbert@spam.example.com")])
        .unwrap();
    let mut mine = new(4, "Hello");
    mine.headers.to = vec![address("norman@example.com")];
    store.upsert_headers(sent, &[mine]).unwrap();
    let people = store.people_like("no").unwrap();
    let emails: Vec<_> = people.iter().map(|one| one.email.as_str()).collect();
    assert_eq!(emails, ["norman@example.com", "nora@example.com"]);
}
