use barre_mime::{Attachment, Message, Risk};

use super::messages::{mailbox, new};
use crate::store::Store;

fn with(names: &[&str]) -> Message {
    let file = |(place, name): (usize, &&str)| Attachment {
        part: place as u32 + 2,
        name: (*name).into(),
        mime: "application/pdf".into(),
        size: 7,
        risk: Risk::Normal,
    };
    Message {
        attachments: names.iter().enumerate().map(file).collect(),
        ..Message::default()
    }
}

fn names(store: &Store) -> Vec<String> {
    let all = store.attachments().unwrap();
    all.into_iter().map(|file| file.name).collect()
}

#[test]
fn files_of_stored_mail_are_listed_newest_first() {
    let (_dir, mut store, _, [inbox, _, _, spam, bills]) = mailbox();
    let old = store.upsert_headers(inbox, &[new(1, "old")]).unwrap()[0];
    let newer = store.upsert_headers(bills, &[new(2, "new")]).unwrap()[0];
    let junk = store.upsert_headers(spam, &[new(3, "junk")]).unwrap()[0];
    store.set_body(old, &with(&["a.pdf", "b.pdf"])).unwrap();
    store.set_body(newer, &with(&["c.pdf"])).unwrap();
    store.set_body(junk, &with(&["virus.pdf"])).unwrap();
    assert_eq!(names(&store), ["c.pdf", "a.pdf", "b.pdf"]);
    let first = &store.attachments().unwrap()[0];
    assert_eq!((first.subject.as_str(), first.size), ("new", 7));
    // Read again, it has other files.
    store.set_body(old, &with(&["d.pdf"])).unwrap();
    assert_eq!(names(&store), ["c.pdf", "d.pdf"]);
    store.remove_uids(bills, &[2]).unwrap();
    assert_eq!(names(&store), ["d.pdf"]);
}

#[test]
fn mail_from_before_the_list_is_read_again() {
    let (_dir, mut store, _, [inbox, ..]) = mailbox();
    let ids = store
        .upsert_headers(inbox, &[new(1, "one"), new(2, "two"), new(3, "no file")])
        .unwrap();
    for id in &ids[..2] {
        store.set_body(*id, &with(&["a.pdf"])).unwrap();
    }
    store.set_body(ids[2], &Message::default()).unwrap();
    store.db.execute("DELETE FROM attachment", []).unwrap();
    assert_eq!(
        store.files_unlisted(i64::MAX, 10).unwrap(),
        [ids[1], ids[0]]
    );
    assert_eq!(store.files_unlisted(ids[1].0, 10).unwrap(), [ids[0]]);
    store
        .set_attachments(ids[1], &with(&["a.pdf"]).attachments)
        .unwrap();
    assert_eq!(store.files_unlisted(i64::MAX, 10).unwrap(), [ids[0]]);
    // It turns out to have none, and is not asked about again.
    store.set_attachments(ids[0], &[]).unwrap();
    assert!(store.files_unlisted(i64::MAX, 10).unwrap().is_empty());
    assert_eq!(names(&store), ["a.pdf"]);
}
