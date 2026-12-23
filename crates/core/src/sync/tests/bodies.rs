use super::*;
use crate::store::BodyState;
use crate::sync::bodies::PART;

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

/// `n` with a text that needs three parts.
fn large(n: u32) -> Vec<u8> {
    let mut mail = raw(n);
    mail.resize(PART as usize * 2 + 10, b'x');
    mail
}

/// On a slow line a large message takes minutes. New mail must not wait.
#[tokio::test]
async fn between_two_parts_the_connection_is_free() {
    let setup = Setup::new();
    setup.fake.deliver("INBOX", large(1));
    let mut mailbox = setup.mailbox();
    mailbox.sync_all(&nothing).await.unwrap();
    let id = setup.rows()[0].id;
    assert!(mailbox.fetch_next_body(0).await.unwrap());
    let state = |id| setup.vault.store().body_state(id).unwrap();
    assert_eq!(state(id), BodyState::Missing);
    setup.fake.deliver("INBOX", raw(2));
    mailbox.sync_inbox(&nothing).await.unwrap();
    while state(id) == BodyState::Missing {
        assert!(mailbox.fetch_next_body(0).await.unwrap());
    }
    let read = setup.vault.read_body(id, ParseOptions::default());
    let text = read.unwrap().unwrap().unwrap().text;
    assert!(text.starts_with("Text of 1xxx"));
    // Nothing was read twice.
    assert_eq!(setup.fake.asked("body INBOX 1"), 1);
}

/// Otherwise the account would connect and fail for ever, and no other message
/// would arrive.
#[tokio::test]
async fn a_message_that_ends_the_connection_does_not_hold_up_the_others() {
    let setup = Setup::new();
    for n in 1..=2 {
        setup.fake.deliver("INBOX", raw(n));
    }
    setup.mailbox().sync_all(&nothing).await.unwrap();
    setup.fake.lock().drop_on = Some("body INBOX 2".into());
    let mut errors = 0;
    for _ in 0..10 {
        // Each error ends the connection.
        let mut mailbox = setup.mailbox();
        loop {
            match mailbox.fetch_next_body(0).await {
                Ok(true) => {}
                Ok(false) => break,
                Err(_) => {
                    errors += 1;
                    break;
                }
            }
        }
        if errors == 1 {
            // The other one comes next.
            assert!(setup.mailbox().fetch_next_body(0).await.unwrap());
            assert_eq!(setup.fake.asked("body INBOX 1"), 1);
        }
    }
    assert_eq!(errors, 3);
    // The next start of Barre tries again.
    setup.fake.lock().drop_on = None;
    setup.vault.store().forget_tries().unwrap();
    assert!(setup.mailbox().fetch_next_body(0).await.unwrap());
    assert_eq!(setup.fake.asked("body INBOX 2"), 1);
}

#[tokio::test]
async fn a_server_that_refuses_everything_for_a_while_marks_nothing() {
    let setup = Setup::new();
    for n in 1..=10 {
        setup.fake.deliver("INBOX", raw(n));
    }
    let mut mailbox = setup.mailbox();
    mailbox.sync_all(&nothing).await.unwrap();
    setup.fake.lock().refuse = Some("body".into());
    let mut steps = 0;
    while mailbox.fetch_next_body(0).await.unwrap() {
        steps += 1;
    }
    assert!(steps < 5, "it asked {steps} times");
    setup.fake.lock().refuse = None;
    while mailbox.fetch_next_body(0).await.unwrap() {}
    assert_eq!(setup.fake.asked("body"), 10);
}

/// The user opened it, so they hear why it does not come.
#[tokio::test]
async fn a_refused_message_that_was_opened_says_why() {
    let setup = Setup::new();
    setup.fake.deliver("INBOX", raw(1));
    let mut mailbox = setup.mailbox();
    mailbox.sync_all(&nothing).await.unwrap();
    setup.fake.lock().refuse = Some("body".into());
    let id = setup.rows()[0].id;
    let from = setup.vault.store().location(id).unwrap().unwrap();
    mailbox.fetch_body(&from).await.unwrap();
    let state = setup.vault.store().body_state(id).unwrap();
    assert!(matches!(state, BodyState::Problem(why) if why.contains("not today")));
}
