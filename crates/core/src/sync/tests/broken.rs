//! The connection ends in the middle of something, again and again.

use super::*;
use crate::store::Target;

#[tokio::test]
async fn what_the_user_should_hear_survives_a_lost_connection() {
    let setup = Setup::new();
    setup.fake.deliver("INBOX", raw(1));
    setup.mailbox().sync_all(&nothing).await.unwrap();
    let id = setup.rows()[0].id;
    let archive = Target::Role(Role::Archive);
    setup.vault.store().shift(&[id], None, archive).unwrap();
    setup.fake.deliver("INBOX", raw(2));
    {
        let mut server = setup.fake.lock();
        server.refuse = Some("move".into());
        server.drop_on = Some("select Trash".into());
    }
    let mut mailbox = setup.mailbox();
    mailbox.sync_all(&nothing).await.unwrap_err();
    let found = mailbox.take_found();
    assert_eq!((found.new.len(), found.refused.len()), (1, 1));
    assert_eq!(mailbox.take_found(), Changes::default());
}
