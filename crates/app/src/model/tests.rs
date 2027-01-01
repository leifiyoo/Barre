use barre_core::protocol::Flag;

use super::*;
use crate::demo::{DemoEngine, DemoState};

fn model(state: DemoState) -> Model {
    let mut model = Model::new(Arc::new(DemoEngine::new(state, 1_798_000_000, None)), false);
    settle(&mut model);
    model
}

fn settle(model: &mut Model) {
    let events = model.engine.events();
    while let Ok(event) = events.try_recv() {
        model.apply(event);
    }
}

fn open_first(model: &mut Model) -> MessageId {
    let id = model.rows[0].id;
    model.selection.click(id);
    model.open(id);
    settle(model);
    id
}

#[test]
fn the_first_view_is_all_inboxes_with_its_unread_count() {
    let model = model(DemoState::Normal);
    assert_eq!(model.title(), "All inboxes");
    let unread = model.rows.iter().filter(|row| row.unread).count();
    assert_eq!(model.unread() as usize, unread);
}

#[test]
fn archiving_opens_the_next_message() {
    let mut model = model(DemoState::Normal);
    let first = open_first(&mut model);
    let second = model.rows[1].id;
    model.move_targets(Command::Archive);
    settle(&mut model);
    assert!(model.row(first).is_none());
    assert_eq!(model.open, Some(second));
    assert!(model.opened.is_some());
    assert_eq!(model.undoable.as_deref(), Some("Archived"));
}

#[test]
fn archiving_nothing_sends_nothing() {
    let mut model = model(DemoState::Normal);
    model.move_targets(Command::Archive);
    settle(&mut model);
    assert_eq!(model.undoable, None);
}

#[test]
fn answers_for_another_view_or_message_are_ignored() {
    let mut model = model(DemoState::Normal);
    let id = open_first(&mut model);
    let opened = model.opened.clone();
    model.show(View::Flagged);
    settle(&mut model);
    let rows = model.rows.clone();
    model.apply(Event::Rows(View::AllInboxes, Vec::new()));
    assert_eq!(model.rows, rows);
    model.apply(Event::Opened(id, Box::new((*opened.unwrap()).clone())));
    assert!(model.opened.is_none());
}

#[test]
fn locking_drops_all_mail_and_late_answers_stay_out() {
    let mut model = model(DemoState::Normal);
    let id = open_first(&mut model);
    let rows = (*model.rows).clone();
    let opened = (*model.opened.clone().unwrap()).clone();
    model.apply(Event::Undoable {
        what: "Archived".into(),
        sent: None,
    });
    model.send(Command::Lock);
    settle(&mut model);
    model.apply(Event::Rows(View::AllInboxes, rows));
    model.open = Some(id);
    model.apply(Event::Opened(id, Box::new(opened)));
    assert!(model.locked && model.rows.is_empty() && model.opened.is_none());
    assert!(model.accounts.is_empty() && model.folders.is_empty());
    assert!(model.undoable.is_none());
    model.open = None;

    model.send(Command::Unlock("".into()));
    settle(&mut model);
    assert!(model.locked && model.unlock_failed.is_some());
    model.send(Command::Unlock("invented".into()));
    settle(&mut model);
    assert!(!model.locked && model.unlock_failed.is_none() && !model.rows.is_empty());
}

#[test]
fn a_failed_send_keeps_its_reason() {
    let mut model = model(DemoState::SendFailed);
    model.show(View::Outbox);
    settle(&mut model);
    assert!(model.failures.contains_key(&model.rows[0].id));
}

#[test]
fn what_is_wrong_is_still_known_after_unlocking() {
    let mut model = model(DemoState::Normal);
    model.apply(Event::Notice(Notice::Offline));
    model.apply(Event::Failures(vec![(
        MessageId(3),
        "The mailbox is full.".into(),
    )]));
    model.apply(Event::Locked);
    model.apply(Event::Unlocked);
    assert!(model.offline && model.failures.contains_key(&MessageId(3)));
}

#[test]
fn from_offers_every_address_of_every_account() {
    let mut model = model(DemoState::Normal);
    model.accounts.truncate(2);
    model.accounts[0].aliases = vec!["mia@alias.example".into(), "m@alias.example".into()];
    model.accounts[0].sender_name = "Mia".into();
    let all = model.own_addresses();
    let emails: Vec<_> = all.iter().map(|one| one.email.as_str()).collect();
    let [first, second] = [0, 1].map(|n| model.accounts[n].address.as_str());
    assert_eq!(
        emails,
        [first, "mia@alias.example", "m@alias.example", second]
    );
    assert!(all[..3].iter().all(|one| one.name == all[0].name));
    let owner = model.account_of("M@alias.example");
    assert_eq!(owner.map(|one| one.id), Some(model.accounts[0].id));
}

#[test]
fn the_servers_are_asked_once_for_a_search() {
    let mut model = model(DemoState::Normal);
    model.search_servers();
    assert_eq!(model.servers, None);
    model.show(View::Search("zebra".into()));
    model.search_servers();
    assert_eq!(model.servers_searched(), Some(&Servers::Asked));
    settle(&mut model);
    assert_eq!(model.servers_searched(), Some(&Servers::Answered(None)));
    // The answer is about other words.
    model.show(View::Search("horse".into()));
    assert_eq!(model.servers_searched(), None);
}

#[test]
fn a_flag_goes_to_one_message_and_leaves_all() {
    let mut model = model(DemoState::Normal);
    let line = model.rows.iter().find(|row| !row.others.is_empty());
    let id = line.unwrap().id;
    model.open(id);
    settle(&mut model);
    let flags = |model: &Model| -> usize {
        let mut all = model.conversation.iter();
        all.by_ref().filter(|row| row.flagged).count()
    };
    model.turn_to(model.conversation[0].id);
    settle(&mut model);
    model.toggle(Flag::Flagged, |row| row.flagged);
    settle(&mut model);
    assert_eq!(flags(&model), 1);
    assert!(model.conversation[0].flagged && model.open_line().unwrap().flagged);
    model.toggle(Flag::Flagged, |row| row.flagged);
    settle(&mut model);
    assert_eq!(flags(&model), 0);
}

/// Anyone can write a mail that joins a conversation.
#[test]
fn spam_takes_one_message_and_leaves_the_rest_of_the_conversation() {
    let mut model = model(DemoState::Normal);
    let line = model.rows.iter().find(|row| !row.others.is_empty());
    let line = line.cloned().unwrap();
    model.selection.click(line.id);
    model.spam_targets();
    settle(&mut model);
    let left = model.rows.iter().find(|row| line.others.contains(&row.id));
    assert_eq!(
        left.map(|row| row.others.len() + 1),
        Some(line.others.len())
    );
}

#[test]
fn an_action_on_one_message_means_the_one_on_screen() {
    let mut model = model(DemoState::Normal);
    let line = model.rows.iter().find(|row| !row.others.is_empty());
    let line = line.cloned().unwrap();
    // It stays in the conversation but leaves the line.
    let archived = line.others[0];
    model.send(Command::Archive(vec![archived]));
    settle(&mut model);
    model.open(line.id);
    settle(&mut model);
    model.turn_to(archived);
    settle(&mut model);
    model.toggle(Flag::Flagged, |row| row.flagged);
    settle(&mut model);
    let flagged = |id| model.row(id).unwrap().flagged;
    assert!(flagged(archived) && !flagged(line.id));
}

#[test]
fn the_message_on_screen_is_meant_before_its_conversation_is_known() {
    let mut model = model(DemoState::Normal);
    let line = model.rows.iter().find(|row| !row.others.is_empty());
    let line = line.cloned().unwrap();
    model.open(line.id);
    settle(&mut model);
    model.turn_to(line.others[0]);
    settle(&mut model);
    // As in the trash, whose messages belong to no conversation.
    model.conversation = Rc::default();
    model.spam_targets();
    settle(&mut model);
    assert!(model.rows.iter().any(|row| row.id == line.id));
}

/// Such as one from a file. The next key would act on others than the one that
/// is read.
#[test]
fn marking_all_closes_a_message_that_is_not_in_the_list() {
    let mut model = model(DemoState::Normal);
    let id = open_first(&mut model);
    model.mark_all();
    assert_eq!(model.open, Some(id));
    model.open = Some(MessageId(-1));
    model.mark_all();
    assert_eq!(model.open, None);
}

#[test]
fn good_news_is_shown_until_an_error_comes() {
    let mut model = model(DemoState::Normal);
    model.apply(Event::Notice(Notice::Done("Saved a.pdf.".into())));
    assert_eq!(model.news.as_deref(), Some("Saved a.pdf."));
    model.apply(Event::Notice(Notice::Error("The disk is full.".into())));
    assert_eq!((model.news, model.error.is_some()), (None, true));
}

#[test]
fn looking_for_mail_ends_with_the_answer_or_the_lock() {
    let engine = DemoEngine::new(DemoState::Normal, 0, None);
    let mut empty = Model::new(Arc::new(engine), false);
    empty.refresh();
    assert!(!empty.refreshing, "without an account nobody would answer");
    let mut model = model(DemoState::Normal);
    model.refresh();
    assert!(model.refreshing);
    model.apply(Event::Refreshed);
    assert!(!model.refreshing);
    model.refresh();
    model.apply(Event::Locked);
    assert!(!model.refreshing);
}

#[test]
fn a_message_that_did_not_open_can_be_asked_for_again() {
    let mut model = model(DemoState::Normal);
    let id = model.rows[0].id;
    let failed = |id| {
        Event::Notice(Notice::NotOpened {
            id,
            reason: "No connection.".into(),
        })
    };
    model.open(id);
    model.apply(failed(id));
    assert_eq!(model.not_opened.as_deref(), Some("No connection."));
    // A second click, and the connection that is back, both try again.
    model.open(id);
    assert!(model.not_opened.is_none());
    model.apply(failed(id));
    model.apply(Event::Notice(Notice::Online));
    assert!(model.not_opened.is_none());
    model.apply(failed(MessageId(-99)));
    assert!(model.not_opened.is_none());
}

mod lifecycle;
