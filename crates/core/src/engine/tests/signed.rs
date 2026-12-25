use super::outbox::{mail, until};
use super::*;
use crate::protocol::Ticket;

#[test]
fn the_signature_goes_out_with_its_formatting_and_logo() {
    let setup = Setup::new(0);
    let run = setup.ready();
    let mut account = setup.store().accounts().unwrap().remove(0);
    account.signature = "<b>Mia Berger</b>".into();
    // The smallest GIF: one pixel.
    account.logo = Some(
        b"GIF89a\x01\x00\x01\x00\x80\x00\x00\x00\x00\x00\xff\xff\xff,\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x02D\x01\x00;"
            .to_vec(),
    );
    run.engine.send(Command::UpdateAccount(account));
    let mut out = mail("Visit");
    out.draft.text = "See you at ten.\n\nMia Berger".into();
    run.engine.send(Command::Send(Ticket(1), out));
    run.taken();
    until("sent", || setup.sent().len() == 1);
    let (_, raw) = setup.sent().remove(0);
    for part in [
        "multipart/related",
        "<b>Mia Berger</b>",
        "Content-ID: <logo>",
    ] {
        assert!(raw.contains(part), "{part} is missing:\n{raw}");
    }
}
