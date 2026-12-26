use std::time::Instant;

use super::messages::{mailbox, new};
use crate::protocol::View;

/// The quality targets of the spec: the inbox within a second, a search within
/// 200 ms. The debug build of the tests is slower than the real one.
#[test]
fn a_hundred_thousand_messages_stay_fast() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    let all: Vec<_> = (1..=100_000)
        .map(|n| {
            new(
                n,
                if n % 1_000 == 0 {
                    "Invoice May"
                } else {
                    "News"
                },
            )
        })
        .collect();
    let start = Instant::now();
    for batch in all.chunks(2_000) {
        store.upsert_headers(inbox, batch).unwrap();
    }
    println!("stored in {:?}", start.elapsed());

    let start = Instant::now();
    assert_eq!(store.rows(&View::AllInboxes, 200, 0).unwrap().len(), 200);
    let first = start.elapsed();
    let start = Instant::now();
    let rows = store.rows(&View::AllInboxes, usize::MAX >> 1, 0).unwrap();
    assert_eq!(rows.len(), 100_000);
    let whole = start.elapsed();
    let start = Instant::now();
    assert_eq!(store.find("invoice ma").unwrap().len(), 20);
    let found = start.elapsed();
    println!("first {first:?}, whole {whole:?}, found {found:?}");
    assert!(first.as_millis() < 500, "{first:?}");
    assert!(found.as_millis() < 1_000, "{found:?}");
}

/// A newsletter or a robot writes thousands of times. Looking through that once
/// for each of their mails takes minutes, and the list waits meanwhile.
#[test]
fn a_sender_of_thousands_does_not_hold_up_the_list() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    let all: Vec<_> = (1..=30_000).map(|n| new(n, "News")).collect();
    for batch in all.chunks(2_000) {
        store.upsert_headers(inbox, batch).unwrap();
    }
    // The newest are on this computer, and nothing has noted their list yet.
    let bodies = "INSERT INTO body(message) SELECT id FROM message ORDER BY id DESC LIMIT 3000";
    store.db.execute_batch(bodies).unwrap();
    let start = Instant::now();
    assert_eq!(store.unlisted().unwrap().len(), 1);
    let took = start.elapsed();
    assert!(took.as_millis() < 1_000, "{took:?}");
}

/// Counting the mails of each sender must not look at the whole mailbox for
/// each of them: everything else waits meanwhile.
#[test]
fn newsletters_are_listed_without_holding_up_the_rest() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    let all: Vec<_> = (1..=30_000).map(|n| new(n, "News")).collect();
    for batch in all.chunks(2_000) {
        store.upsert_headers(inbox, batch).unwrap();
    }
    // Hundreds of senders, as in a mailbox of some years.
    let lists = "UPDATE message SET list = 'x', from_address = 'news' || (id % 500)";
    store.db.execute_batch(lists).unwrap();
    let start = Instant::now();
    store.mailing_lists().unwrap();
    let took = start.elapsed();
    assert!(took.as_millis() < 1_000, "{took:?}");
}
