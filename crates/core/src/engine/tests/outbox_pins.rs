//! Certificates that the user accepted, when sending.

use super::outbox::{mail, until};
use super::*;
use crate::protocol::Ticket;

#[test]
fn a_changed_certificate_for_sending_also_waits_for_the_user() {
    let setup = Setup::new(1);
    let run = setup.ready();
    let changed = NetError::CertificateChanged {
        fingerprint: [7; 32],
    };
    setup.answer_sending_with(Some(changed.into()));
    run.engine.send(Command::Send(Ticket(1), mail("Visit")));
    let account = run.state(|state| matches!(state, AccountState::CertificateChanged { .. }));
    setup.answer_sending_with(None);
    run.engine
        .send(Command::TrustCertificate(account.id, [7; 32]));
    until("sent", || setup.sent().len() == 1);
    let pins = setup.to.outbox.lock().unwrap().pins.clone();
    assert_eq!(pins, [None, Some([7; 32])]);
}

/// The server for sending can be the same host with another certificate.
#[test]
fn a_certificate_counts_only_for_its_port() {
    let setup = Setup::new(1);
    // Turns the time for undo off.
    drop(setup.ready());
    setup.refuse(Some(NetError::CertificateChanged {
        fingerprint: [7; 32],
    }));
    let run = setup.start();
    let account = run.state(|state| matches!(state, AccountState::CertificateChanged { .. }));
    setup.refuse(None);
    run.engine
        .send(Command::TrustCertificate(account.id, [7; 32]));
    run.state(|state| *state == AccountState::Ready);
    run.engine.send(Command::Send(Ticket(1), mail("Visit")));
    until("sent", || setup.sent().len() == 1);
    assert_eq!(setup.to.outbox.lock().unwrap().pins, [None]);
}
