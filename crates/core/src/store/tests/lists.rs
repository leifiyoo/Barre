use barre_mime::Unsubscribe;

use super::messages::{address, mailbox, new};

/// One mail of each sender, with a way to leave.
#[test]
fn senders_of_mail_that_matters_are_no_newsletters() {
    let (_dir, mut store, _, [inbox, _, sent, ..]) = mailbox();
    let from = |n, sender: &str, subject: &str| {
        let mut mail = new(n, subject);
        mail.headers.from = vec![address(sender)];
        mail
    };
    let mut pinned = from(4, "club@example.com", "Hello");
    pinned.flags.flagged = true;
    let mails = [
        from(1, "news@example.com", "Weekly news"),
        from(2, "shop@example.com", "Your invoice for May"),
        from(3, "billing@example.com", "May"),
        pinned,
        from(5, "friend@example.com", "Weekly news"),
    ];
    let ids = store.upsert_headers(inbox, &mails).unwrap();
    let way = Unsubscribe::Page("https://news.example/u".into());
    for id in ids {
        store.set_list(id, Some(&way)).unwrap();
    }
    let mut answer = new(6, "Re: Weekly news");
    answer.headers.to = vec![address("Friend@example.com")];
    store.upsert_headers(sent, &[answer]).unwrap();
    let lists = store.mailing_lists().unwrap();
    let shown: Vec<_> = lists.iter().map(|list| list.address.as_str()).collect();
    assert_eq!(shown, ["news@example.com"]);
}
