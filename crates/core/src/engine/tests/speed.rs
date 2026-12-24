//! Measures the quality targets of the spec. The numbers count only in a release
//! build:
//!
//! `cargo test --release -p barre-core --lib quality_targets -- --ignored --nocapture`

use barre_mime::Message;

use super::*;
use crate::store::tests::messages::new;

const MAILS: u32 = 100_000;
/// Mails that answer each other.
const TOGETHER: u32 = 4;
const WORDS: [&str; 16] = [
    "meeting", "invoice", "tomorrow", "garden", "please", "ticket", "window", "samples", "paper",
    "morning", "delivery", "question", "answer", "holiday", "number", "station",
];

/// About 100 words, and each mail has other ones.
fn text(n: u32) -> String {
    let mut seed = n.wrapping_mul(2_654_435_761);
    let words = (0..100).map(|_| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let word = WORDS[(seed >> 16) as usize % WORDS.len()];
        format!("{word}{}", (seed >> 20) % 40)
    });
    words.collect::<Vec<_>>().join(" ")
}

/// An inbox with everything stored, as after a first sync.
fn fill(setup: &Setup) {
    let mut store = setup.store();
    store.hurry();
    let account = store.accounts().unwrap()[0].id;
    let inbox = barre_net::RemoteFolder {
        path: "INBOX".into(),
        name: "INBOX".into(),
        role: Some(barre_net::Role::Inbox),
    };
    store.set_folders(account, &[inbox]).unwrap();
    let inbox = store.places(account).unwrap()[0].id;
    let all: Vec<_> = (1..=MAILS)
        .map(|n| {
            let mut one = new(n, &format!("Subject {}", n / TOGETHER));
            one.headers.references = vec![format!("talk-{}@example.com", n / TOGETHER)];
            one
        })
        .collect();
    for some in all.chunks(2_000) {
        for (id, mail) in store.upsert_headers(inbox, some).unwrap().iter().zip(some) {
            let message = Message {
                headers: mail.headers.clone(),
                text: text(mail.uid),
                ..Message::default()
            };
            store.set_body(*id, &message).unwrap();
        }
    }
}

#[test]
#[ignore = "takes a minute, and only a release build counts"]
fn quality_targets() {
    let setup = Setup::new(0);
    setup.refuse(Some(NetError::Unreachable));
    let start = Instant::now();
    fill(&setup);
    println!("stored in {:?}", start.elapsed());

    let start = Instant::now();
    let run = setup.start();
    let rows = |run: &Running, wanted: View, least: usize| {
        run.wait("rows", |event| match event {
            Event::Rows(view, rows) if view == wanted && rows.len() >= least => Some(rows.len()),
            _ => None,
        })
    };
    rows(&run, View::AllInboxes, 50);
    let first = start.elapsed();
    let whole = (MAILS / TOGETHER) as usize;
    rows(&run, View::AllInboxes, whole);
    println!("start: first rows {first:?}, all {:?}", start.elapsed());
    std::thread::sleep(Duration::from_secs(2));

    let mut slowest = Duration::ZERO;
    for words in [
        "garden7",
        "garden7 invoice12",
        "gard",
        "g",
        "Subject 512",
        "mia",
    ] {
        let start = Instant::now();
        run.engine.send(Command::Find(words.into()));
        run.wait("found", |event| {
            matches!(event, Event::Found(found, _) if found == words).then_some(())
        });
        let found = start.elapsed();
        let start = Instant::now();
        run.engine.send(Command::Show(View::Search(words.into())));
        rows(&run, View::Search(words.into()), 1);
        let listed = start.elapsed();
        println!("{words:?}: command search {found:?}, list {listed:?}");
        slowest = slowest.max(found).max(listed);
        std::thread::sleep(Duration::from_millis(1_500));
    }
    let start = Instant::now();
    run.engine.send(Command::Show(View::AllInboxes));
    rows(&run, View::AllInboxes, 50);
    let back = start.elapsed();
    println!("back to the inbox {back:?}, slowest search {slowest:?}");
    if !cfg!(debug_assertions) {
        // The window needs some of the second too.
        assert!(first < Duration::from_millis(500));
        assert!(slowest < Duration::from_millis(200));
        assert!(back < Duration::from_millis(200));
    }
}
