use super::*;
use crate::protocol::{Destination, Filter};

fn with(filter: Filter) -> Settings {
    Settings {
        filters: vec![filter],
        ..Settings::default()
    }
}

/// Waits until the connection that hears of new mail is there.
fn listening(setup: &Setup) {
    while setup.to.open.load(Ordering::SeqCst) < 2 {
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn a_filter_moves_new_mail_and_leaves_what_was_there() {
    let setup = Setup::new(1);
    let run = setup.start();
    run.state(|state| *state == AccountState::Ready);
    run.rows(1);
    run.engine.send(Command::SetSettings(Box::new(with(Filter {
        from: "mia@".into(),
        move_to: Destination::Archive,
        ..Filter::default()
    }))));
    listening(&setup);
    setup.to.fake.deliver("INBOX", raw(2));
    run.engine.send(Command::Refresh);
    run.wait("the end", |event| {
        matches!(event, Event::Refreshed).then_some(())
    });
    run.engine.send(Command::Show(View::AllArchived));
    let archived = run.wait("the archive", |event| match event {
        Event::Rows(View::AllArchived, rows) if !rows.is_empty() => Some(rows),
        _ => None,
    });
    assert_eq!(archived[0].subject, "mail 2");
    run.engine.send(Command::Show(View::AllInboxes));
    let inbox = run.wait("the inbox", |event| match event {
        Event::Rows(View::AllInboxes, rows) => Some(rows),
        _ => None,
    });
    assert_eq!(inbox.len(), 1);
    assert_eq!(inbox[0].subject, "mail 1");
}

#[test]
fn a_filter_marks_new_mail_and_only_mail_that_fits() {
    let setup = Setup::new(0);
    let run = setup.start();
    run.state(|state| *state == AccountState::Ready);
    run.engine.send(Command::SetSettings(Box::new(with(Filter {
        subject: "MAIL 1".into(),
        mark_read: true,
        flag: true,
        ..Filter::default()
    }))));
    listening(&setup);
    setup.to.fake.deliver("INBOX", raw(1));
    setup.to.fake.deliver("INBOX", raw(2));
    run.engine.send(Command::Refresh);
    let rows = run.wait("both, one marked", |event| match event {
        Event::Rows(_, rows) if rows.len() == 2 && rows.iter().any(|row| row.flagged) => Some(rows),
        _ => None,
    });
    for row in rows {
        let fits = row.subject == "mail 1";
        assert_eq!((row.flagged, row.unread), (fits, !fits), "{}", row.subject);
    }
}
