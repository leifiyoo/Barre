use barre_mime::{Attachment, Message, Risk};
use jiff::Timestamp;
use jiff::tz::TimeZone;
use rusqlite::Connection;

use super::messages::{NOW, address, mailbox, new};
use crate::protocol::{MessageId, View};
use crate::store::Store;
use crate::store::migrate::migrate;
use crate::store::schema::VERSIONS;

fn found(store: &Store, text: &str) -> Vec<String> {
    let rows = store.rows(&View::Search(text.into()), 10, 0).unwrap();
    rows.into_iter().map(|row| row.subject).collect()
}

fn with_file() -> Message {
    Message {
        attachments: vec![Attachment {
            part: 2,
            name: "plan.pdf".into(),
            mime: "application/pdf".into(),
            size: 1,
            risk: Risk::Normal,
        }],
        ..Message::default()
    }
}

#[test]
fn a_search_can_name_the_sender_the_recipient_and_the_file() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    let mut from_jon = new(1, "from jon");
    from_jon.headers.from = vec![address("jon@example.com")];
    let mut to_jon = new(2, "to somebody");
    to_jon.headers.cc = vec![address("jon@example.com")];
    let ids = store
        .upsert_headers(inbox, &[from_jon, to_jon, new(3, "about jon")])
        .unwrap();
    assert_eq!(found(&store, "from:jon"), ["from jon"]);
    assert_eq!(found(&store, "to:jon@example.com"), ["to somebody"]);
    assert_eq!(found(&store, "jon").len(), 3);
    assert_eq!(found(&store, "jon from:mia"), ["about jon", "to somebody"]);
    store.set_body(ids[2], &with_file()).unwrap();
    assert_eq!(found(&store, "has:attachment"), ["about jon"]);
    assert_eq!(found(&store, "has:attachment from:jon").len(), 0);
}

#[test]
fn a_day_begins_and_ends_a_search() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    let mut old = new(1, "old");
    old.received = NOW - 30 * 24 * 60 * 60;
    store.upsert_headers(inbox, &[old, new(2, "new")]).unwrap();
    let day = Timestamp::from_second(NOW).unwrap();
    let day = day.to_zoned_datetime(TimeZone::system()).date();
    assert_eq!(found(&store, &format!("after:{day}")), ["new"]);
    assert_eq!(found(&store, &format!("before:{day}")), ["old"]);
    assert_eq!(found(&store, &format!("old after:{day}")).len(), 0);
}

#[test]
fn hostile_text_is_only_text() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    store
        .upsert_headers(inbox, &[new(1, "rent NEAR May")])
        .unwrap();
    for text in [
        "\"",
        "'",
        "*",
        "-",
        "rent*",
        "\"rent",
        "rent NEAR May",
        "NEAR(rent May)",
        "^rent",
        "{subject}:rent",
        "text:x OR rent",
        "from:\"",
        "has:\" OR 1",
        "a\0b",
        "?3",
        "(",
        "from:-",
    ] {
        let search = View::Search(text.into());
        assert!(store.rows(&search, 10, 0).is_ok(), "{text}");
    }
    assert_eq!(found(&store, "rent* \"NEAR May\""), ["rent NEAR May"]);
    assert_eq!(found(&store, "text:rent").len(), 0);
}

#[test]
fn what_the_server_found_is_shown_too() {
    let (_dir, mut store, _, [inbox, _, _, spam, _]) = mailbox();
    let batch = [new(1, "one"), new(2, "two"), new(3, "three")];
    let ids = store.upsert_headers(inbox, &batch).unwrap();
    let thrown = store.upsert_headers(spam, &[new(4, "four")]).unwrap();
    let shown = |text: &str, elsewhere: &[MessageId]| {
        let search = View::Search(text.into());
        let rows = store.rows_and(&search, elsewhere, 10, 0).unwrap();
        rows.into_iter().map(|row| row.subject).collect::<Vec<_>>()
    };
    assert_eq!(shown("one", &[ids[2], thrown[0]]), ["three", "one"]);
    // Whether it has a file is not known before it is here.
    assert_eq!(shown("one has:attachment", &[ids[2]]), ["three"]);
}

#[test]
fn an_older_database_keeps_its_search() {
    let mut db = Connection::open_in_memory().unwrap();
    migrate(&mut db, &VERSIONS[..5]).unwrap();
    db.execute_batch(
        "INSERT INTO account(id, address, name, sender_name, signature, aliases, keep_offline,
            notify, servers) VALUES (1, '', '', '', '', '', '', 1, '');
        INSERT INTO message(id, account, key, thread, from_name, from_address, subject, date, size)
            VALUES (7, 1, x'00', 7, '', '', '', 0, 0);
        INSERT INTO message_search(rowid, sender, subject, text) VALUES (7, 'me', 'Rent', 'May');
        INSERT INTO contact(message, address, address_look, name_look, name)
            VALUES (7, 'jon@example.com', '', '', 'Jon');",
    )
    .unwrap();
    migrate(&mut db, VERSIONS).unwrap();
    let count = |db: &Connection, words: &str| -> i64 {
        let count = "SELECT count(*) FROM message_search WHERE message_search MATCH ?1";
        db.query_row(count, [words], |row| row.get(0)).unwrap()
    };
    assert_eq!(
        count(&db, "sender : me AND text : may AND recipients : jon"),
        1
    );
    db.execute("DELETE FROM message", []).unwrap();
    assert_eq!(count(&db, "rent"), 0);
}

#[test]
fn a_search_can_ask_for_subject_state_and_size() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    let mut large = new(1, "Rent May");
    large.size = 3 * 1024 * 1024;
    let mut read = new(2, "About the rent");
    read.flags.seen = true;
    read.flags.flagged = true;
    let other = new(3, "Lunch");
    store.upsert_headers(inbox, &[large, read, other]).unwrap();
    assert_eq!(found(&store, "subject:rent").len(), 2);
    assert_eq!(found(&store, "subject:rent is:unread"), ["Rent May"]);
    assert_eq!(found(&store, "is:pinned"), ["About the rent"]);
    assert_eq!(found(&store, "larger:2mb"), ["Rent May"]);
    assert!(found(&store, "subject:\"' OR 1=1 --").is_empty());
}
