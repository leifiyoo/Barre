use std::time::{Duration, Instant, UNIX_EPOCH};

use super::to_fake::an_ai;
use super::*;
use crate::protocol::View;

#[test]
fn a_new_mail_gets_one_line_once() {
    let setup = Setup::new(0);
    let long = format!(
        "Message-ID: <long@example.com>\r\nFrom: Mia <mia@example.com>\r\n\
         Subject: Lunch\r\n\r\n{}",
        "Shall we have lunch on Friday? ".repeat(30)
    );
    let now = UNIX_EPOCH.elapsed().unwrap().as_secs().cast_signed();
    for raw in [long.into_bytes(), crate::sync::tests::fake::raw(2)] {
        let uid = setup.to.fake.deliver("INBOX", raw);
        setup.to.fake.arrived("INBOX", uid, now);
    }
    setup.store().set_ai(&an_ai("right", u64::MAX)).unwrap();
    let store = setup.store();
    let mut settings = store.settings().unwrap();
    settings.list_summaries = true;
    store.set_settings(&settings).unwrap();
    drop(store);
    let run = setup.start();
    let end = Instant::now() + Duration::from_secs(10);
    let line = loop {
        let rows = setup.store().rows(&View::AllInboxes, 10, 0).unwrap();
        if let Some(row) = rows.into_iter().find(|row| row.summarized) {
            break row.preview;
        }
        assert!(Instant::now() < end, "no line was made");
        std::thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(line, "right says one.");
    run.settle();
    // The short mail says it itself, and nothing is asked twice.
    assert_eq!(setup.to.ai.lock().unwrap().asked.len(), 1);
    run.engine.send(Command::DisconnectAi);
    let end = Instant::now() + Duration::from_secs(10);
    while setup.store().settings().unwrap().list_summaries {
        assert!(Instant::now() < end, "still turned on");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_refused_mail_does_not_keep_the_others_without_a_line() {
    let setup = Setup::new(0);
    let now = UNIX_EPOCH.elapsed().unwrap().as_secs().cast_signed();
    // The refused one is the newer one, so it is asked first.
    for (subject, date) in [("Lunch", now - 60), ("Secret", now)] {
        let text = "Shall we have lunch on Friday? ".repeat(30);
        let raw = format!(
            "Message-ID: <{subject}@example.com>\r\nFrom: mia@example.com\r\n\
             Subject: {subject}\r\n\r\n{text}"
        );
        let uid = setup.to.fake.deliver("INBOX", raw.into_bytes());
        setup.to.fake.arrived("INBOX", uid, date);
    }
    setup.to.ai.lock().unwrap().refuses = Some("Secret");
    setup.store().set_ai(&an_ai("right", u64::MAX)).unwrap();
    let store = setup.store();
    let mut settings = store.settings().unwrap();
    settings.list_summaries = true;
    store.set_settings(&settings).unwrap();
    drop(store);
    let _run = setup.start();
    let end = Instant::now() + Duration::from_secs(10);
    loop {
        let rows = setup.store().rows(&View::AllInboxes, 10, 0).unwrap();
        if rows
            .iter()
            .any(|row| row.summarized && row.subject == "Lunch")
        {
            break;
        }
        assert!(Instant::now() < end, "no line was made");
        std::thread::sleep(Duration::from_millis(5));
    }
}
