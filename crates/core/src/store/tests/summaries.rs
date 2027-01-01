use barre_mime::{ParseOptions, Unsubscribe};

use super::messages::{NOW, mailbox, new};
use crate::protocol::{MessageId, Settings, SummaryLimit, View};
use crate::store::{NewMessage, Store};

/// Stored with their text, which is what the AI would read.
fn stored(
    store: &mut Store,
    folder: crate::protocol::FolderId,
    mails: &[NewMessage],
) -> Vec<MessageId> {
    let ids = store.upsert_headers(folder, mails).unwrap();
    let message = barre_mime::parse(b"Subject: x\r\n\r\nHello", &ParseOptions::default()).unwrap();
    for id in &ids {
        store.set_body(*id, &message).unwrap();
    }
    ids
}

#[test]
fn only_new_unread_mail_of_people_is_summed_up() {
    let (_dir, mut store, _, [inbox, archive, ..]) = mailbox();
    let mut read = new(2, "read");
    read.flags.seen = true;
    let mut old = new(3, "old");
    old.received = NOW - 10 * 24 * 60 * 60;
    let ids = stored(
        &mut store,
        inbox,
        &[new(1, "news"), read, old, new(4, "mine")],
    );
    let way = Unsubscribe::Page("https://news.example/u".into());
    store.set_list(ids[0], Some(&way)).unwrap();
    stored(&mut store, archive, &[new(5, "filed")]);
    assert_eq!(store.next_to_summarize(NOW).unwrap(), Some(ids[3]));
    store.set_summary(ids[3], "Lunch on Friday", NOW).unwrap();
    assert_eq!(store.next_to_summarize(NOW).unwrap(), None);
}

#[test]
fn with_all_mail_also_read_old_and_list_mail_is_summed_up() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    let mut read = new(1, "read");
    read.flags.seen = true;
    let mut old = new(2, "old");
    old.received = NOW - 10 * 24 * 60 * 60;
    let ids = stored(&mut store, inbox, &[read, old]);
    assert_eq!(store.next_to_summarize(NOW).unwrap(), None);
    let settings = Settings {
        summarize_all: true,
        ..store.settings().unwrap()
    };
    store.set_settings(&settings).unwrap();
    assert_eq!(store.next_to_summarize(NOW).unwrap(), Some(ids[0]));
    // One without an answer is passed over for a day.
    store.set_summary_unanswered(ids[0], NOW).unwrap();
    assert_eq!(store.next_to_summarize(NOW).unwrap(), Some(ids[1]));
    let tomorrow = NOW + 25 * 60 * 60;
    assert_eq!(store.next_to_summarize(tomorrow).unwrap(), Some(ids[0]));
    // One that got no line is looked at again under other rules.
    store.set_summary(ids[1], "", NOW).unwrap();
    assert_eq!(store.next_to_summarize(NOW).unwrap(), None);
    store.forget_skipped_summaries().unwrap();
    assert_eq!(store.next_to_summarize(NOW).unwrap(), Some(ids[1]));
}

#[test]
fn a_day_has_the_limit_that_the_user_chose() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    let mails: Vec<_> = (1..=11).map(|n| new(n, "hello")).collect();
    stored(&mut store, inbox, &mails);
    let settings = Settings {
        summaries_a_day: SummaryLimit::Ten,
        ..store.settings().unwrap()
    };
    store.set_settings(&settings).unwrap();
    // One without an answer went out as well.
    let id = store.next_to_summarize(NOW).unwrap().unwrap();
    store.set_summary_unanswered(id, NOW).unwrap();
    for _ in 0..9 {
        let id = store.next_to_summarize(NOW).unwrap().unwrap();
        store.set_summary(id, "A line", NOW).unwrap();
    }
    assert_eq!(store.next_to_summarize(NOW).unwrap(), None);
    let tomorrow = NOW + 25 * 60 * 60;
    assert!(store.next_to_summarize(tomorrow).unwrap().is_some());
    let settings = Settings {
        summaries_a_day: SummaryLimit::NoLimit,
        ..settings
    };
    store.set_settings(&settings).unwrap();
    assert!(store.next_to_summarize(NOW).unwrap().is_some());
}

#[test]
fn the_list_shows_the_line_only_while_it_is_turned_on() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    let ids = stored(&mut store, inbox, &[new(1, "hello")]);
    store.set_summary(ids[0], "Lunch on Friday", NOW).unwrap();
    let row = |store: &Store| store.rows(&View::AllInboxes, 10, 0).unwrap().remove(0);
    assert!(!row(&store).summarized);
    let settings = Settings {
        list_summaries: true,
        ..store.settings().unwrap()
    };
    store.set_settings(&settings).unwrap();
    assert_eq!(row(&store).preview, "Lunch on Friday");
    assert!(row(&store).summarized);
    assert_eq!(
        store.conversation(ids[0]).unwrap()[0].preview,
        "Lunch on Friday"
    );
    let notified = store.worth_announcing(&ids, false).unwrap();
    assert!(!notified[0].summarized);
    assert_ne!(notified[0].preview, "Lunch on Friday");
}
