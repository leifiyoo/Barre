use super::messages::{mailbox, new};
use super::*;
use crate::protocol::{FolderId, MessageId, Role, View};
use crate::store::Target;

fn subjects(store: &Store, view: &View) -> Vec<String> {
    let rows = store.rows(view, 10, 0).unwrap();
    rows.into_iter().map(|row| row.subject).collect()
}

fn two(store: &mut Store, inbox: FolderId) -> Vec<MessageId> {
    let mails = [new(1, "older"), new(2, "newer")];
    store.upsert_headers(inbox, &mails).unwrap()
}

#[test]
fn a_snoozed_message_leaves_the_inbox_until_its_time() {
    let (_dir, mut store, account, [inbox, ..]) = mailbox();
    let ids = two(&mut store, inbox);
    let snoozed = store.snooze(&ids[1..], 100).unwrap();
    assert_eq!(snoozed, ids[1..]);
    for view in [View::AllInboxes, View::Folder(inbox)] {
        assert_eq!(subjects(&store, &view), ["older"]);
    }
    let rows = store.rows(&View::Snoozed, 10, 0).unwrap();
    assert_eq!(
        (rows[0].subject.as_str(), rows[0].wakes),
        ("newer", Some(100))
    );
    assert_eq!(store.next_wake().unwrap(), Some(100));
    assert_eq!(store.folders(account).unwrap()[0].unread, 1);
    assert_eq!(store.wake_due(99).unwrap(), []);
    assert_eq!(store.wake_due(100).unwrap(), ids[1..]);
    assert_eq!(store.next_wake().unwrap(), None);
    assert_eq!(subjects(&store, &View::Snoozed), [""; 0]);
}

#[test]
fn a_woken_message_is_at_the_top() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    let ids = two(&mut store, inbox);
    assert_eq!(subjects(&store, &View::AllInboxes), ["newer", "older"]);
    store.snooze(&ids[..1], 100).unwrap();
    store.wake_due(i64::MAX - 1).unwrap();
    for view in [View::AllInboxes, View::Folder(inbox)] {
        assert_eq!(subjects(&store, &view), ["older", "newer"]);
    }
}

#[test]
fn the_one_that_wakes_first_comes_first() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    let ids = two(&mut store, inbox);
    store.snooze(&ids[..1], 200).unwrap();
    store.snooze(&ids[1..], 100).unwrap();
    assert_eq!(subjects(&store, &View::Snoozed), ["newer", "older"]);
    store.snooze(&ids[1..], 300).unwrap();
    assert_eq!(subjects(&store, &View::Snoozed), ["older", "newer"]);
}

#[test]
fn moving_a_snoozed_message_ends_the_snooze() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    let ids = two(&mut store, inbox);
    store.snooze(&ids, 100).unwrap();
    let archive = Target::Role(Role::Archive);
    store.shift(&ids[..1], None, archive).unwrap();
    assert_eq!(subjects(&store, &View::Snoozed), ["newer"]);
    assert_eq!(store.wake_due(100).unwrap(), ids[1..]);
}

#[test]
fn only_what_is_in_an_inbox_can_be_snoozed() {
    let (_dir, mut store, _, [_, archive, ..]) = mailbox();
    let ids = store.upsert_headers(archive, &[new(1, "filed")]).unwrap();
    assert_eq!(store.snooze(&ids, 100).unwrap(), []);
    assert_eq!(store.next_wake().unwrap(), None);
}
