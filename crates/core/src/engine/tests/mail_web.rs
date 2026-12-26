//! Pictures on servers, mailing lists and blocked senders.

use super::*;
use crate::protocol::RemoteImages;

const PICTURE: &str = "https://img.example/a.bmp";

/// One pixel.
fn bitmap() -> Vec<u8> {
    let mut bytes = b"BM\x3a\0\0\0\0\0\0\0\x36\0\0\0\x28\0\0\0\x01\0\0\0\x01\0\0\0".to_vec();
    bytes.extend(b"\x01\0\x18\0\0\0\0\0\x04\0\0\0");
    bytes.extend([0; 16]);
    bytes.extend([9, 9, 9, 0]);
    bytes
}

fn from(sender: &str, more: &str) -> Vec<u8> {
    format!(
        "Message-ID: <{sender}{}@x>\r\nFrom: News <{sender}>\r\nTo: me@example.com\r\n{more}\
         Subject: from {sender}\r\nContent-Type: text/html\r\n\r\n\
         <p>Hi</p><img src=\"{PICTURE}\" alt=\"A\">",
        more.len()
    )
    .into_bytes()
}

impl Setup {
    pub(super) fn with_mail(mails: &[Vec<u8>]) -> Self {
        let setup = Self::new(0);
        for mail in mails {
            setup.to.fake.deliver("INBOX", mail.clone());
        }
        let mut web = setup.to.web.lock().unwrap();
        web.pictures.insert(PICTURE.into(), bitmap());
        drop(web);
        setup
    }

    fn asked(&self) -> usize {
        self.to.web.lock().unwrap().asked.len()
    }

    fn change(&self, change: impl FnOnce(&mut Settings)) {
        let store = self.store();
        let mut settings = store.settings().unwrap();
        change(&mut settings);
        store.set_settings(&settings).unwrap();
    }
}

impl Running {
    fn picture(&self) -> String {
        self.wait("a picture", |event| match event {
            Event::Image(_, key, _) => Some(key),
            Event::Notice(Notice::Error(error)) => panic!("{error}"),
            _ => None,
        })
    }

    /// Everything that was asked for before is done.
    pub(super) fn settle(&self) {
        self.engine.send(Command::Find("nothing".into()));
        self.wait("an answer", |event| {
            matches!(event, Event::Found(..)).then_some(())
        });
        std::thread::sleep(Duration::from_millis(50));
    }

    pub(super) fn done(&self) -> String {
        self.wait("news", |event| match event {
            Event::Notice(Notice::Done(news)) => Some(news),
            _ => None,
        })
    }
}

#[test]
fn a_picture_on_a_server_waits_for_a_click() {
    let setup = Setup::with_mail(&[from("news@example.com", "")]);
    let run = setup.start();
    let id = run.rows(1)[0].id;
    assert!(!run.opened(id).images_allowed);
    run.settle();
    assert_eq!(setup.asked(), 0);
    run.engine.send(Command::LoadImages(id));
    assert_eq!(run.picture(), PICTURE);
    assert_eq!(setup.asked(), 1);
    // The click was for that one time.
    assert!(!run.opened(id).images_allowed);
    run.settle();
    assert_eq!(setup.asked(), 1);
}

#[test]
fn pictures_of_a_trusted_sender_come_at_once() {
    let setup = Setup::with_mail(&[from("news@example.com", "")]);
    let run = setup.start();
    let id = run.rows(1)[0].id;
    run.opened(id);
    run.engine.send(Command::Trust("News@example.com".into()));
    assert_eq!(run.picture(), PICTURE);
    assert!(run.opened(id).images_allowed);
}

#[test]
fn the_setting_decides_about_pictures() {
    let setup = Setup::with_mail(&[from("news@example.com", "")]);
    setup.change(|settings| settings.remote_images = RemoteImages::Always);
    let run = setup.start();
    let id = run.rows(1)[0].id;
    assert!(run.opened(id).images_allowed);
    assert_eq!(run.picture(), PICTURE);
    // In the spam folder it still takes a click.
    run.engine.send(Command::Spam(vec![id]));
    run.rows(0);
    assert!(!run.opened(id).images_allowed);
    drop(run);
    setup.change(|settings| settings.remote_images = RemoteImages::Never);
    let run = setup.start();
    run.rows(0);
    run.opened(id);
    run.engine.send(Command::LoadImages(id));
    run.settle();
    assert_eq!(setup.asked(), 1);
}

#[test]
fn pictures_that_do_not_come_are_mentioned_once() {
    let setup = Setup::with_mail(&[from("news@example.com", "")]);
    let damaged = b"no picture".to_vec();
    setup
        .to
        .web
        .lock()
        .unwrap()
        .pictures
        .insert(PICTURE.into(), damaged);
    let run = setup.start();
    let id = run.rows(1)[0].id;
    run.opened(id);
    run.engine.send(Command::LoadImages(id));
    assert_eq!(run.error(), "The images could not be loaded.");
}

#[test]
fn one_click_leaves_a_list() {
    let list = "List-Unsubscribe: <https://news.example/u>\r\n\
                List-Unsubscribe-Post: List-Unsubscribe=One-Click\r\n";
    let setup = Setup::with_mail(&[from("news@example.com", list)]);
    let run = setup.start();
    let id = run.rows(1)[0].id;
    run.opened(id);
    run.engine.send(Command::Unsubscribe(id));
    let said = run.wait("what happened", |event| match event {
        Event::Notice(Notice::Done(said)) => Some(said),
        Event::Notice(Notice::Error(error)) => panic!("{error}"),
        _ => None,
    });
    assert_eq!(
        said,
        "Unsubscribed from news@example.com. It can take a few days."
    );
    assert_eq!(
        setup.to.web.lock().unwrap().left,
        ["https://news.example/u"]
    );
    setup.to.web.lock().unwrap().stays = true;
    run.engine.send(Command::Unsubscribe(id));
    assert!(run.error().starts_with("You are still subscribed. "));
}

#[test]
fn newsletters_are_listed_and_noted_as_left() {
    let list = "List-Unsubscribe: <https://news.example/u>\r\n\
                List-Unsubscribe-Post: List-Unsubscribe=One-Click\r\n";
    let setup = Setup::with_mail(&[from("news@example.com", list), from("mia@example.com", "")]);
    let run = setup.start();
    // Opening stores the body, which is what names the list.
    for row in run.rows(2) {
        run.opened(row.id);
    }
    let lists = |left: bool| {
        run.wait("the newsletters", |event| match event {
            Event::Lists(lists) if lists.iter().any(|one| one.left == left) => Some(lists),
            _ => None,
        })
    };
    run.engine.send(Command::ShowLists);
    let found = lists(false);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].address, "news@example.com");
    run.engine.send(Command::Unsubscribe(found[0].id));
    assert_eq!(lists(true).len(), 1);
    run.wait("the end of it", |event| {
        matches!(event, Event::Left(id) if id == found[0].id).then_some(())
    });
}

#[test]
fn a_list_can_be_left_with_a_mail() {
    let list = "List-Unsubscribe: <mailto:leave@news.example?subject=out%207>\r\n";
    let setup = Setup::with_mail(&[from("news@example.com", list)]);
    // The time to undo a mail does not hold this one back.
    setup.change(|settings| settings.undo_send = crate::protocol::UndoSend::ThirtySeconds);
    let run = setup.start();
    let id = run.rows(1)[0].id;
    run.opened(id);
    run.engine.send(Command::Unsubscribe(id));
    let end = Instant::now() + Duration::from_secs(10);
    while setup.sent().is_empty() {
        assert!(Instant::now() < end, "nothing was sent");
        std::thread::sleep(Duration::from_millis(2));
    }
    let (to, text) = setup.sent().remove(0);
    assert_eq!(to, ["leave@news.example"]);
    assert!(text.contains("Subject: out 7\r\n"));
    let said = run.wait("what happened", |event| match event {
        Event::Notice(Notice::Done(said)) => Some(said),
        _ => None,
    });
    assert!(said.starts_with("A mail to leave@news.example "), "{said}");
    assert!(setup.to.web.lock().unwrap().left.is_empty());
}

#[test]
fn mail_of_a_blocked_sender_goes_to_spam() {
    let setup = Setup::with_mail(&[from("news@example.com", ""), raw(1)]);
    let run = setup.start();
    run.state(|state| *state == AccountState::Ready);
    run.rows(2);
    let spam = |setup: &Setup| setup.to.fake.lock().folders["Spam"].mails.len();
    let wait_for = |count| {
        let end = Instant::now() + Duration::from_secs(10);
        while spam(&setup) != count {
            assert!(Instant::now() < end, "not {count} in spam");
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    run.engine.send(Command::Block("News@example.com".into()));
    assert_eq!(run.rows(1)[0].subject, "mail 1");
    wait_for(1);
    while setup.to.open.load(Ordering::SeqCst) < 2 {
        std::thread::sleep(Duration::from_millis(2));
    }
    setup
        .to
        .fake
        .deliver("INBOX", from("news@example.com", "X-A: 1\r\n"));
    wait_for(2);
    setup.to.fake.deliver("INBOX", raw(2));
    let new = run.wait("new mail", |event| match event {
        Event::NewMail(new) => Some(new),
        _ => None,
    });
    assert_eq!(new[0].text, "mail 2");
    let rows = run.rows(2);
    assert_eq!(new[0].open, Some(rows[0].id));
    assert_eq!(rows[0].subject, "mail 2");
}

#[test]
fn undo_takes_the_block_back() {
    let setup = Setup::with_mail(&[from("news@example.com", "")]);
    let run = setup.start();
    run.state(|state| *state == AccountState::Ready);
    run.rows(1);
    let blocked = |run: &Running, count: usize| {
        run.wait("settings", |event| match event {
            Event::Settings(new) if new.blocked_senders.len() == count => Some(()),
            _ => None,
        });
    };
    run.engine.send(Command::Block("news@example.com".into()));
    blocked(&run, 1);
    run.rows(0);
    run.engine.send(Command::Undo);
    blocked(&run, 0);
    run.rows(1);
    run.engine.send(Command::Block("ME@example.com".into()));
    assert_eq!(run.error(), "This is your own address.");
}

#[test]
fn pictures_that_are_too_large_count_as_well() {
    let many: String = (0..30)
        .map(|n| format!("<img src='https://img.example/{n}.png' alt='A'>"))
        .collect();
    let mut mail = from("news@example.com", "");
    mail.extend(many.into_bytes());
    let setup = Setup::with_mail(&[mail]);
    setup.to.web.lock().unwrap().floods = true;
    let run = setup.start();
    let id = run.rows(1)[0].id;
    run.opened(id);
    run.engine.send(Command::LoadImages(id));
    run.picture();
    run.settle();
    // One that fits, and at most 50 MB of those that do not.
    let asked = setup.asked();
    assert!((2..=6).contains(&asked), "{asked}");
}
