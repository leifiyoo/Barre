use super::*;
use crate::store::BodyState;

#[tokio::test]
async fn bodies_arrive_in_the_background_newest_first() {
    let setup = Setup::new();
    for n in 1..=3 {
        setup.fake.deliver("INBOX", raw(n));
    }
    setup.fake.deliver("Archive", raw(4));
    let mut mailbox = setup.mailbox();
    mailbox.sync_all(&nothing).await.unwrap();
    let since = offline_since(KeepOffline::Year, NOW);
    while mailbox.fetch_next_body(since).await.unwrap() {}
    let log = setup.fake.lock().log.clone();
    let asked: Vec<_> = log.iter().filter(|line| line.starts_with("body")).collect();
    assert_eq!(
        asked,
        [
            "body INBOX 3",
            "body INBOX 2",
            "body INBOX 1",
            "body Archive 1"
        ]
    );
    let row = setup.rows().remove(0);
    assert_eq!(row.preview, "Text of 3");
    let read = setup.vault.read_body(row.id, ParseOptions::default());
    let message = read.unwrap().unwrap().unwrap();
    assert_eq!(message.text, "Text of 3");
}

#[tokio::test]
async fn older_messages_wait_until_they_are_opened() {
    let setup = Setup::new();
    setup.fake.deliver("INBOX", raw(1));
    let mut mailbox = setup.mailbox();
    mailbox.sync_all(&nothing).await.unwrap();
    assert!(!mailbox.fetch_next_body(NOW + 100).await.unwrap());
    let id = setup.rows()[0].id;
    let options = ParseOptions::default;
    assert!(setup.vault.read_body(id, options()).unwrap().is_none());
    let from = setup.vault.store().location(id).unwrap().unwrap();
    mailbox.fetch_body(&from).await.unwrap();
    assert!(setup.vault.read_body(id, options()).unwrap().is_some());
}

/// A small hostile mail can use up the full time of the worker.
#[tokio::test]
async fn a_message_that_cannot_be_read_is_tried_once() {
    let setup = Setup::new();
    let mail = [raw(1), b" Explode".to_vec()].concat();
    setup.fake.deliver("INBOX", mail);
    let mut mailbox = setup.mailbox();
    // Its headers alone are refused here as well, so it has no subject.
    mailbox.sync_all(&nothing).await.unwrap();
    assert_eq!(setup.subjects(), [""]);
    assert!(mailbox.fetch_next_body(0).await.unwrap());
    assert!(!mailbox.fetch_next_body(0).await.unwrap());
    let id = setup.rows()[0].id;
    let state = setup.vault.store().body_state(id).unwrap();
    assert!(matches!(state, BodyState::Problem(_)));
}

#[tokio::test]
async fn a_message_that_vanished_meanwhile_leaves_the_list() {
    let setup = Setup::new();
    setup.fake.deliver("INBOX", raw(1));
    let mut mailbox = setup.mailbox();
    mailbox.sync_all(&nothing).await.unwrap();
    setup
        .fake
        .lock()
        .folders
        .get_mut("INBOX")
        .unwrap()
        .mails
        .clear();
    assert!(mailbox.fetch_next_body(0).await.unwrap());
    assert_eq!(setup.rows(), []);
}

#[tokio::test]
async fn a_uid_of_another_time_is_not_fetched() {
    let setup = Setup::new();
    setup.fake.deliver("INBOX", raw(1));
    setup.mailbox().sync_all(&nothing).await.unwrap();
    setup.fake.lock().folders.get_mut("INBOX").unwrap().validity = 9;
    let error = setup.mailbox().fetch_next_body(0).await.unwrap_err();
    assert!(matches!(error, SyncError::Net(NetError::Gone)));
    assert_eq!(setup.fake.asked("body"), 0);
}

#[tokio::test]
async fn a_damaged_file_is_fetched_again() {
    let setup = Setup::new();
    setup.fake.deliver("INBOX", raw(1));
    let mut mailbox = setup.mailbox();
    mailbox.sync_all(&nothing).await.unwrap();
    mailbox.fetch_next_body(0).await.unwrap();
    let id = setup.rows()[0].id;
    let file = setup
        ._dir
        .path()
        .join(format!("mail/{:02x}/{}.mail", id.0, id.0));
    std::fs::write(file, "broken").unwrap();
    let read = setup.vault.read_body(id, ParseOptions::default()).unwrap();
    assert!(read.is_none());
    assert!(mailbox.fetch_next_body(0).await.unwrap());
}
