//! The window hears what became of a draft or an undo.

use super::outbox::mail;
use super::*;
use crate::protocol::Ticket;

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
