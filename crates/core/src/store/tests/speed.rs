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
