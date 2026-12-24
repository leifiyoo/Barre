use super::*;
use crate::protocol::Flag;

fn answer(n: u32, to: u32) -> Vec<u8> {
    format!(
        "Message-ID: <{n}@example.com>\r\nIn-Reply-To: <{to}@example.com>\r\n\
         From: Mia <mia@example.com>\r\nSubject: Re: mail {to}\r\n\r\nText of {n}"
    )
    .into_bytes()
}

impl Running {
    fn conversation(&self, id: MessageId, wanted: impl Fn(&[Row]) -> bool) -> Vec<Row> {
        self.wait("the conversation", |event| match event {
            Event::Conversation(of, rows) if of == id && wanted(&rows) => Some(rows),
            _ => None,
        })
    }
}

#[test]
fn the_open_message_comes_with_its_conversation() {
    let setup = Setup::new(1);
    setup.to.fake.deliver("INBOX", answer(2, 1));
    let run = setup.start();
    let row = run.rows(1).remove(0);
    assert_eq!((row.others.len(), row.count), (1, 2));
    assert_eq!(row.opens, row.others[0]);
    run.engine.send(Command::Open(row.opens));
    let all = run.conversation(row.opens, |rows| rows.len() == 2);
    assert_eq!(all[1].id, row.id);
    // What changes is reported again.
    run.engine.send(Command::Set {
        ids: vec![row.opens],
        flag: Flag::Seen,
        on: true,
    });
    run.conversation(row.opens, |rows| !rows[0].unread);
    // Without grouping, each stands for itself.
    run.engine.send(Command::SetSettings(Box::new(Settings {
        conversations: false,
        ..Settings::default()
    })));
    let rows = run.rows(2);
    assert!(
        rows.iter()
            .all(|row| row.count == 1 && row.others.is_empty())
    );
}
