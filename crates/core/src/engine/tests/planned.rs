use std::time::Duration;

use super::outbox::{mail, until};
use super::{Engine, Running, Setup};
use crate::protocol::{Command, Event, MessageId, Notice, Outgoing, Ticket, View};
use crate::sync::changes::now;

fn at(subject: &str, at: i64) -> Outgoing {
    Outgoing {
        at: Some(at),
        ..mail(subject)
    }
}

impl Running {
    fn scheduled(&self) -> (MessageId, i64) {
        self.wait("a scheduled mail", |event| match event {
            Event::Scheduled(all) => all.into_iter().next(),
            _ => None,
        })
    }
}

#[test]
fn a_mail_waits_for_its_time() {
    let setup = Setup::new(0);
    let run = setup.ready();
    let later = now() + 3600;
    run.engine
        .send(Command::Send(Ticket(1), at("Later", later)));
    assert_eq!(run.scheduled().1, later);
    std::thread::sleep(Duration::from_millis(300));
    assert!(setup.sent().is_empty());
}

#[test]
fn a_mail_goes_out_when_its_time_has_come_also_after_a_restart() {
    let setup = Setup::new(0);
    let run = setup.ready();
    let soon = now() + 2;
    run.engine.send(Command::Send(Ticket(1), at("Soon", soon)));
    run.scheduled();
    drop(run);
    std::thread::sleep(Duration::from_millis(2500));
    assert!(setup.sent().is_empty());
    let _run = setup.start();
    until("the mail sent", || !setup.sent().is_empty());
}

#[test]
fn a_time_in_the_past_is_refused() {
    let setup = Setup::new(0);
    let run = setup.ready();
    run.engine
        .send(Command::Send(Ticket(1), at("Past", now() - 1)));
    let reason = run.wait("a refusal", |event| match event {
        Event::Notice(Notice::NotSent { reason, .. }) => Some(reason),
        _ => None,
    });
    assert!(reason.contains("still to come"), "{reason}");
}

#[test]
fn an_unscheduled_mail_is_a_draft_and_is_not_sent() {
    let setup = Setup::new(0);
    let run = setup.ready();
    run.engine.send(Command::Send(
        Ticket(1),
        at("Changed my mind", now() + 3600),
    ));
    let (id, _) = run.scheduled();
    run.engine.send(Command::Unschedule(id));
    run.wait("the draft", |event| match event {
        Event::Notice(Notice::Unscheduled(one)) => (one == id).then_some(()),
        _ => None,
    });
    let store = setup.store();
    assert!(store.planned().unwrap().is_empty());
    assert!(
        store
            .next_outgoing(store.accounts().unwrap()[0].id)
            .unwrap()
            .is_none()
    );
    assert_eq!(store.rows(&View::AllDrafts, 10, 0).unwrap()[0].id, id);
}

/// Its new date cannot be written, as on a full disk.
#[test]
fn a_planned_mail_that_cannot_be_dated_waits_again() {
    fn block(folder: &std::path::Path) {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                block(&path);
            } else {
                // A new file is written under this name first.
                let _ = std::fs::create_dir(path.with_extension("new"));
            }
        }
    }
    let setup = Setup::new(0);
    let run = setup.ready();
    run.engine
        .send(Command::Send(Ticket(1), at("Later", now() + 3600)));
    let (id, _) = run.scheduled();
    block(setup.dir.path());
    let store = setup.store();
    store
        .send_later(id, 0, crate::store::Delay::Network)
        .unwrap();
    // Another mail wakes the outbox.
    run.engine.send(Command::Send(Ticket(2), mail("Wake up")));
    let account = crate::protocol::AccountId(1);
    until("it waits again", || {
        let next = store.next_outgoing(account).unwrap();
        next.is_some_and(|(waits, due)| waits == id && due > now())
    });
}
