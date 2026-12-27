use super::*;
use crate::protocol::Flag;
use crate::store::tests::messages::new;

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

/// Such as at Gmail, where a folder stands for a label.
#[test]
fn a_view_with_messages_in_many_folders_is_complete() {
    let setup = Setup::new(0);
    setup.refuse(Some(NetError::Unreachable));
    let mut store = setup.store();
    let account = store.accounts().unwrap()[0].id;
    let labels = ["INBOX", "All", "Starred", "Important", "Family"];
    let labels = labels.map(|path| barre_net::RemoteFolder {
        path: path.into(),
        name: path.into(),
        role: None,
    });
    store.set_folders(account, &labels).unwrap();
    let mails: Vec<_> = (1..=60)
        .map(|n| {
            let mut one = new(n, "starred");
            one.flags.flagged = true;
            one
        })
        .collect();
    for place in store.places(account).unwrap() {
        store.upsert_headers(place.id, &mails).unwrap();
    }
    let run = setup.start();
    run.engine.send(Command::Show(View::Flagged));
    run.wait("all 60", |event| match event {
        Event::Rows(View::Flagged, rows) => (rows.len() == 60).then_some(()),
        _ => None,
    });
}

#[test]
fn a_view_with_few_long_conversations_is_complete() {
    let setup = Setup::new(10);
    for n in 11..=300 {
        setup.to.fake.deliver("INBOX", answer(n, (n - 1) % 10 + 1));
    }
    let run = setup.start();
    run.state(|state| *state == AccountState::Ready);
    run.engine.send(Command::Show(View::AllInboxes));
    let end = Instant::now() + Duration::from_secs(5);
    run.wait("all 300", |event| {
        assert!(Instant::now() < end, "some are missing");
        match event {
            Event::Rows(_, rows) => {
                let all: usize = rows.iter().map(|row| 1 + row.others.len()).sum();
                (all == 300).then_some(())
            }
            _ => None,
        }
    });
    run.settle();
    // Nothing else changes now, so only choosing the view can show it.
    while run.engine.events.try_recv().is_ok() {}
    run.engine.send(Command::Show(View::AllInboxes));
    run.engine.send(Command::Find("nothing".into()));
    let mut last = 0;
    run.wait("an answer", |event| match event {
        Event::Rows(_, rows) => {
            last = rows.iter().map(|row| 1 + row.others.len()).sum();
            None
        }
        Event::Found(..) => Some(()),
        _ => None,
    });
    assert_eq!(last, 300);
}

#[test]
fn a_reply_finds_the_draft_that_answers_the_mail() {
    let setup = Setup::new(1);
    let run = setup.start();
    let asked = run.rows(1).remove(0).id;
    run.engine.send(Command::Open(asked));
    let name = run.opened(asked).message.headers.message_id;
    assert!(name.is_some());
    let find = || {
        run.engine.send(Command::FindDraft(asked));
        run.wait("the answer", |event| match event {
            Event::DraftFound(to, found) if to == asked => Some(found),
            _ => None,
        })
    };
    assert!(find().is_none());
    let mut draft = super::outbox::mail("Re: mail 1");
    draft.writing = Some(crate::protocol::Ticket(1));
    draft.draft.in_reply_to = name.clone();
    run.engine.send(Command::SaveDraft(draft));
    run.wait("saved", |event| {
        matches!(event, Event::Notice(Notice::Saved(_))).then_some(())
    });
    let (_, found) = *find().unwrap();
    assert!(found.draft);
    assert_eq!(found.message.headers.in_reply_to, name);
    // Blind copies stay with it.
    assert_eq!(found.message.headers.bcc.len(), 1);
}
