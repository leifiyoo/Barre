//! The window hears what became of a draft or an undo.

use super::outbox::mail;
use super::*;
use crate::protocol::Ticket;

#[test]
fn each_save_is_answered() {
    let setup = Setup::new(0);
    let run = setup.ready();
    let answer = |mut mail: crate::protocol::Outgoing| {
        mail.writing = Some(Ticket(3));
        run.engine.send(Command::SaveDraft(mail));
        run.wait("an answer", |event| match event {
            Event::Notice(Notice::Saved(Ticket(3))) => Some(None),
            Event::Notice(Notice::NotSaved { ticket, reason }) => {
                assert_eq!(ticket, Ticket(3));
                Some(Some(reason))
            }
            _ => None,
        })
    };
    assert_eq!(answer(mail("Later")), None);
    // An attachment of a message that does not exist.
    let mut broken = mail("Later");
    broken.parts = vec![(MessageId(999), 1)];
    let reason = answer(broken).unwrap();
    assert!(reason.contains("attachment"), "{reason}");
}

#[test]
fn undo_that_comes_too_late_brings_nothing_back() {
    let setup = Setup::new(0);
    let run = setup.start();
    run.state(|state| *state == AccountState::Ready);
    run.engine.send(Command::Send(Ticket(1), mail("Visit")));
    run.taken();
    {
        let store = setup.store();
        let next = store.next_outgoing(crate::protocol::AccountId(1)).unwrap();
        store.begin_sending(next.unwrap().0).unwrap();
    }
    run.engine.send(Command::Undo);
    assert_eq!(run.taken_back(), None);
}
