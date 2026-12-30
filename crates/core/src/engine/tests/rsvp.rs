use barre_mime::Answer;

use super::*;

#[test]
fn the_reader_only_gets_a_receipt_for_a_queued_reply() {
    let invite = b"Message-ID: <choir@example.com>\r\nFrom: Mia <mia@example.com>\r\n\
        To: me@example.com\r\nSubject: Choir\r\nContent-Type: text/calendar\r\n\r\n\
        BEGIN:VCALENDAR\r\nMETHOD:REQUEST\r\nBEGIN:VEVENT\r\nUID:choir\r\n\
        SUMMARY:Choir\r\nORGANIZER:mailto:mia@example.com\r\nDTSTART:20261231T120000Z\r\n\
        END:VEVENT\r\nEND:VCALENDAR\r\n";
    let setup = Setup::with_mail(&[raw(1), invite.to_vec()]);
    let run = setup.ready();
    run.engine.send(Command::Show(View::AllInboxes));
    let rows = run.rows(2);
    for subject in ["mail 1", "Choir"] {
        let id = rows.iter().find(|row| row.subject == subject).unwrap().id;
        let _ = run.opened(id);
        let (queued, receipt) = async_channel::bounded(1);
        run.engine.send(Command::AnswerInvite {
            id,
            answer: Answer::Accept,
            queued,
        });
        // The next command is processed after the engine has made its decision.
        run.settle();
        if subject == "Choir" {
            assert_eq!(receipt.try_recv(), Ok(()));
        } else {
            assert!(matches!(
                receipt.try_recv(),
                Err(async_channel::TryRecvError::Closed)
            ));
        }
    }
}
