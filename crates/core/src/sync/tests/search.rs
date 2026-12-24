use barre_net::{NetError, SearchFor};

use super::*;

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
    let found = mailbox.search(&text("of 2")).await.unwrap();
    let rows = setup.rows();
    let wanted = rows.iter().find(|row| row.subject == "mail 2").unwrap();
    assert_eq!(found, [wanted.id]);
    assert_eq!(setup.fake.asked("search Trash"), 0);
    // One folder that cannot be read does not hide the others.
    setup.fake.lock().refuse = Some("search INBOX".into());
    assert_eq!(mailbox.search(&text("Text")).await.unwrap().len(), 1);
    setup.fake.lock().refuse = None;
    setup.fake.lock().drop_on = Some("search".into());
    let lost = mailbox.search(&text("Text")).await;
    assert!(matches!(lost, Err(SyncError::Net(NetError::Unreachable))));
}
