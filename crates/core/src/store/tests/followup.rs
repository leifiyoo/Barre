use super::messages::{NOW, address, mailbox, new};
use super::*;
use crate::protocol::{AccountId, MessageId, Role, View};
use crate::store::{Copy, People, Target};

const DAY: i64 = 86_400;
/// Later than any reminder that a test asks for.
const LATER: i64 = i64::MAX - 1;

/// Sends a mail and asks to be reminded after three days.
fn send(store: &mut Store, account: AccountId, copy: Copy) -> MessageId {
    let headers = barre_mime::Headers {
        message_id: Some("mine@example.com".into()),
        from: vec![address("me@example.com")],
        subject: "Offer".into(),
        ..barre_mime::Headers::default()
    };
    let people = People {
        to: vec![address("mia@example.com")],
        ..People::default()
    };
    let id = store
        .add_written(account, &headers, 100, &people, NOW)
        .unwrap();
    store
        .queue_with(
            id,
            "me@example.com",
            NOW,
            None,
            None,
            SendOptions {
                planned: false,
                remind: Some(3),
            },
        )
        .unwrap();
    store.begin_sending(id).unwrap().unwrap();
    store.sent(id, copy).unwrap();
    id
}

fn subjects(store: &Store, view: &View) -> Vec<String> {
    let rows = store.rows(view, 10, 0).unwrap();
    rows.into_iter().map(|row| row.subject).collect()
}

/// A mail of Mia that answers the one that was sent.
fn answer(n: u32) -> NewMessage {
    let mut answer = new(n, "Re: Offer");
    answer.headers.in_reply_to = Some("mine@example.com".into());
    answer
}

#[test]
fn an_unanswered_mail_comes_back_to_the_inbox_after_its_days() {
    let (_dir, mut store, account, [inbox, ..]) = mailbox();
    let mut newer = new(1, "newer");
    // Older than the time of the reminder, newer than nothing else.
    newer.received = 1_000;
    store.upsert_headers(inbox, &[newer]).unwrap();
    let id = send(&mut store, account, Copy::Ours);
    assert_eq!(subjects(&store, &View::AllInboxes), ["newer"]);
    let due = store.next_reminder().unwrap().unwrap();
    assert!(due >= crate::sync::now() + 3 * DAY - 60);
    assert_eq!(store.remind_due(due - 1).unwrap(), []);
    assert_eq!(store.remind_due(due).unwrap(), [(id, "Offer".into(), true)]);
    assert_eq!(store.remind_due(due).unwrap(), []);
    assert_eq!(store.next_reminder().unwrap(), None);
    for view in [View::AllInboxes, View::Folder(inbox)] {
        // At the top, by the time of the reminder.
        assert_eq!(subjects(&store, &view), ["Offer", "newer"]);
        let rows = store.conversations(&view, 10).unwrap();
        assert!(rows[0].unanswered && !rows[1].unanswered);
    }
}

#[test]
fn an_answer_before_the_time_ends_the_reminder() {
    let (_dir, mut store, account, [inbox, ..]) = mailbox();
    send(&mut store, account, Copy::Ours);
    store.upsert_headers(inbox, &[answer(1)]).unwrap();
    assert_eq!(store.remind_due(LATER).unwrap(), []);
    assert_eq!(store.next_reminder().unwrap(), None);
    assert_eq!(subjects(&store, &View::AllInboxes), ["Re: Offer"]);
}

#[test]
fn an_answer_after_the_time_takes_the_reminder_away() {
    let (_dir, mut store, account, [inbox, ..]) = mailbox();
    send(&mut store, account, Copy::Ours);
    store.remind_due(LATER).unwrap();
    store.upsert_headers(inbox, &[answer(1)]).unwrap();
    assert_eq!(subjects(&store, &View::AllInboxes), ["Re: Offer"]);
    let rows = store.conversations(&View::AllSent, 10).unwrap();
    assert!(rows.iter().all(|row| !row.unanswered));
}

#[test]
fn archiving_a_reminder_leaves_the_mail_in_the_sent_folder() {
    let (_dir, mut store, account, _) = mailbox();
    let id = send(&mut store, account, Copy::Ours);
    store.remind_due(LATER).unwrap();
    let left = store.put_away(&[id], &View::AllInboxes).unwrap();
    assert_eq!(left, []);
    store
        .shift(&left, None, Target::Role(Role::Archive))
        .unwrap();
    assert_eq!(subjects(&store, &View::AllInboxes), [""; 0]);
    assert_eq!(subjects(&store, &View::AllSent), ["Offer"]);
}

#[test]
fn archiving_in_the_sent_folder_moves_the_mail() {
    let (_dir, mut store, account, _) = mailbox();
    let id = send(&mut store, account, Copy::Ours);
    store.remind_due(LATER).unwrap();
    assert_eq!(store.put_away(&[id], &View::AllSent).unwrap(), [id]);
}

#[test]
fn a_gmail_answer_joins_the_mail_that_barre_wrote() {
    let (_dir, mut store, account, [inbox, _, sent, ..]) = mailbox();
    // Gmail puts the mail into the sent folder itself.
    send(&mut store, account, Copy::Theirs);
    let mut copy = new(1, "Offer");
    copy.headers.message_id = Some("mine@example.com".into());
    copy.content = None;
    copy.gmail_thread = Some(7);
    store.upsert_headers(sent, &[copy]).unwrap();
    let mut answer = new(2, "Re: Offer");
    answer.gmail_thread = Some(7);
    store.upsert_headers(inbox, &[answer]).unwrap();
    assert_eq!(store.remind_due(LATER).unwrap(), []);
}
