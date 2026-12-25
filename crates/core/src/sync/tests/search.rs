use barre_net::{NetError, SearchFor};

use super::*;
use crate::sync::jobs::Job;

impl Mailbox<Fake> {
    async fn look(&mut self, word: &str) -> Result<Option<Vec<MessageId>>, SyncError> {
        let (done, answer) = tokio::sync::oneshot::channel();
        self.search(&text(word), done, &|| {}).await?;
        Ok(answer.await.unwrap())
    }
}

fn text(word: &str) -> SearchFor {
    SearchFor {
        text: vec![word.into()],
        ..SearchFor::default()
    }
}

#[tokio::test]
async fn the_server_finds_text_that_is_not_here() {
    let setup = Setup::new();
    for n in 1..=3 {
        setup.fake.deliver("INBOX", raw(n));
    }
    setup.fake.deliver("Archive", raw(4));
    setup.fake.deliver("Trash", raw(2));
    let mut mailbox = setup.mailbox();
    mailbox.sync_all(&nothing).await.unwrap();
    let found = mailbox.look("of 2").await.unwrap().unwrap();
    let rows = setup.rows();
    let wanted = rows.iter().find(|row| row.subject == "mail 2").unwrap();
    assert_eq!(found, [wanted.id]);
    assert_eq!(setup.fake.asked("search Trash"), 0);
    // One folder that cannot be read does not hide the others.
    setup.fake.lock().refuse = Some("search INBOX".into());
    assert_eq!(mailbox.look("Text").await.unwrap().unwrap().len(), 1);
    setup.fake.lock().refuse = None;
    setup.fake.lock().drop_on = Some("search".into());
    let lost = mailbox.look("Text").await;
    assert!(matches!(lost, Err(SyncError::Net(NetError::Unreachable))));
}

#[tokio::test]
async fn a_search_that_nobody_waits_for_ends_and_others_get_their_turn() {
    let setup = Setup::new();
    setup.fake.deliver("INBOX", raw(1));
    setup.fake.deliver("Archive", raw(2));
    let (send, jobs) = async_channel::unbounded();
    let mut mailbox = setup.mailbox_with(jobs);
    mailbox.sync_all(&nothing).await.unwrap();
    let (done, answer) = tokio::sync::oneshot::channel();
    let (next, second) = tokio::sync::oneshot::channel();
    // The second one waits already, so it is served after the first folder.
    send.try_send(Job::Search(text("of 2"), next)).unwrap();
    send.try_send(Job::SyncNow).unwrap();
    let all = mailbox
        .serve(Job::Search(text("Text"), done), &nothing)
        .await
        .unwrap();
    assert!(all, "the sync that was asked for is not forgotten");
    assert_eq!(second.await.unwrap().unwrap().len(), 1);
    assert_eq!(answer.await.unwrap().unwrap().len(), 2);
    let before = setup.fake.asked("search");
    let (done, answer) = tokio::sync::oneshot::channel();
    drop(answer);
    mailbox.search(&text("Text"), done, &nothing).await.unwrap();
    assert_eq!(setup.fake.asked("search"), before);
}
