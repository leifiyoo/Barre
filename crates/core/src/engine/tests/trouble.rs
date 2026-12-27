use barre_mime::{Bitmap, Message, Page, ParseOptions, Sheet};
use barre_worker::Look;

use super::*;
use crate::sandbox::{Files, WorkerError};

/// Reading every preview takes many seconds on a busy build machine.
const SLOW: Duration = Duration::from_secs(60);

/// Some servers close the second connection without a word.
#[test]
fn a_server_that_allows_one_connection_still_works() {
    let mut setup = Setup::new(30);
    setup.to.most = 1;
    let run = setup.start();
    run.wait_up_to(SLOW, "all previews", |event| match event {
        Event::Rows(_, rows) => {
            (rows.len() == 30 && rows.iter().all(|row| !row.preview.is_empty())).then_some(())
        }
        _ => None,
    });
    std::thread::sleep(Duration::from_millis(3_500));
    // One that works, and a few tries for the one that waits.
    let tries = setup.to.pins.lock().unwrap().len();
    assert!(tries <= 4, "{tries} sign-ins");
}

/// Such as one that a virus scanner is looking at.
#[test]
fn a_file_that_cannot_be_deleted_does_not_stop_the_start() {
    let setup = Setup::new(1);
    // Nobody can delete a folder like a file.
    let stuck = setup.dir.path().join("mail/05/5.mail");
    std::fs::create_dir_all(&stuck).unwrap();
    let old = setup.dir.path().join("mail/06/6.mail");
    std::fs::create_dir_all(old.parent().unwrap()).unwrap();
    std::fs::write(&old, "of a deleted message").unwrap();
    let run = setup.start();
    run.rows(1);
    let end = Instant::now() + Duration::from_secs(5);
    while old.exists() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!old.exists() && stuck.exists());
}

/// Providers count the sign-ins, so a busy one must not get more of them just
/// because the user clicks around.
#[test]
fn a_busy_server_is_left_alone_for_a_while() {
    let setup = Setup::new(1);
    setup.to.fake.lock().drop_on = Some("body".into());
    let run = setup.start();
    let id = run.rows(1)[0].id;
    drop(run);
    setup.refuse(Some(NetError::Busy));
    setup.to.pins.lock().unwrap().clear();
    let sign_ins = || setup.to.pins.lock().unwrap().len();
    let run = setup.start();
    let end = Instant::now() + Duration::from_secs(5);
    while sign_ins() == 0 && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(2));
    }
    for _ in 0..3 {
        std::thread::sleep(Duration::from_millis(300));
        // The user hears at once that the message cannot come.
        run.engine.send(Command::Open(id));
        while !run.not_opened().contains("not on this computer") {}
    }
    assert_eq!(sign_ins(), 1);
}

/// Notes how many read at the same time.
#[derive(Default)]
struct Slow {
    now: AtomicUsize,
    most: AtomicUsize,
}

impl Reader for Slow {
    fn parse(&self, raw: Vec<u8>, options: ParseOptions) -> Result<Message, WorkerError> {
        let now = self.now.fetch_add(1, Ordering::SeqCst) + 1;
        self.most.fetch_max(now, Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(60));
        self.now.fetch_sub(1, Ordering::SeqCst);
        Plain::default().parse(raw, options)
    }

    fn attachment(&self, raw: Vec<u8>, part: u32) -> Result<Vec<u8>, WorkerError> {
        Plain::default().attachment(raw, part)
    }

    fn image(&self, bytes: Vec<u8>) -> Result<Bitmap, WorkerError> {
        Plain::default().image(bytes)
    }

    fn icons(&self, page: Vec<u8>) -> Result<Vec<String>, WorkerError> {
        Plain::default().icons(page)
    }

    fn face(&self, bytes: Vec<u8>) -> Result<Bitmap, WorkerError> {
        Plain::default().face(bytes)
    }

    fn draw(&self, html: String, pictures: Files, look: Look) -> Result<Page, WorkerError> {
        Plain::default().draw(html, pictures, look)
    }

    fn document(&self, file: Vec<u8>, number: u32, look: Look) -> Result<Sheet, WorkerError> {
        Plain::default().document(file, number, look)
    }

    fn pdf(
        &self,
        parts: Vec<(String, Files)>,
        look: Look,
        width: u32,
        sheets: Vec<Vec<barre_mime::Slice>>,
    ) -> Result<Vec<u8>, WorkerError> {
        Plain::default().pdf(parts, look, width, sheets)
    }
}

/// Holding the arrow key opens many messages a second.
#[test]
fn going_through_the_list_starts_only_a_few_readers() {
    let setup = Setup::new(20);
    let run = setup.start();
    let rows = run.wait_up_to(SLOW, "all previews", |event| match event {
        Event::Rows(_, rows) => {
            (rows.len() == 20 && rows.iter().all(|row| !row.preview.is_empty())).then_some(rows)
        }
        _ => None,
    });
    drop(run);
    setup.refuse(Some(NetError::Unreachable));
    let reader = Arc::new(Slow::default());
    let run = setup.start_reading_with(reader.clone());
    run.rows(20);
    for row in &rows[..19] {
        run.engine.send(Command::Open(row.id));
        std::thread::sleep(Duration::from_millis(3));
    }
    run.opened(rows[19].id);
    let most = reader.most.load(Ordering::SeqCst);
    assert!((1..=3).contains(&most), "{most} at the same time");
}

#[test]
fn a_message_that_is_not_here_says_so_offline() {
    let setup = Setup::new(1);
    setup.to.fake.lock().drop_on = Some("body".into());
    let run = setup.start();
    let id = run.rows(1)[0].id;
    setup.refuse(Some(NetError::Unreachable));
    run.engine.send(Command::Open(id));
    assert!(run.not_opened().contains("not on this computer"));
}

#[test]
fn a_database_that_cannot_be_opened_is_explained() {
    let setup = Setup::new(0);
    std::fs::write(database(setup.dir.path()), "not a database".repeat(500)).unwrap();
    let _ = std::fs::remove_file(setup.dir.path().join("mail.db-wal"));
    let run = setup.start();
    let error = run.cannot_open();
    assert!(error.contains("cannot be read"), "{error}");
    // The setup screen waits for this one.
    let login = NewLogin::Password("a password".into());
    run.engine
        .send(Command::SignIn(crate::protocol::AccountId(1), login));
    let why = run.wait("an answer", |event| match event {
        Event::Notice(Notice::NotAdded(why)) => Some(why),
        _ => None,
    });
    assert_eq!(
        why,
        crate::protocol::NotAdded::Reason("The mail on this computer cannot be opened.".into())
    );
}

/// Such as a virus scanner that blocks it, or a full disk elsewhere.
#[test]
fn trouble_on_this_computer_is_said_once() {
    let setup = Setup::new(1);
    let missing = setup.dir.path().join("no-such-worker.exe");
    let run = setup.start_reading_with(Arc::new(Worker::new(missing)));
    assert!(run.error().contains("process that reads messages"));
    // It tries again after a second and after two.
    let end = Instant::now() + Duration::from_millis(3_500);
    while Instant::now() < end {
        if let Ok(Event::Notice(Notice::Error(error))) = run.engine.events.try_recv() {
            panic!("again: {error}");
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn stored_mail_opens_without_a_connection() {
    let setup = Setup::new(2);
    let id = {
        let run = setup.start();
        // The preview comes from the stored text.
        run.wait("a preview", |event| match event {
            Event::Rows(_, rows)
                if rows.len() == 2 && rows.iter().all(|r| !r.preview.is_empty()) =>
            {
                Some(rows[0].id)
            }
            _ => None,
        })
    };
    setup.refuse(Some(NetError::Unreachable));
    let run = setup.start();
    run.rows(2);
    run.wait("offline", |event| {
        matches!(event, Event::Notice(Notice::Offline)).then_some(())
    });
    assert_eq!(run.opened(id).message.text, "Text of 2");
    // The next try gets through.
    setup.refuse(None);
    run.wait("online", |event| {
        matches!(event, Event::Notice(Notice::Online)).then_some(())
    });
}

/// The mail is stored by then, so no later sync would call it new.
#[test]
fn new_mail_is_announced_even_if_the_connection_ends_then() {
    let setup = Setup::new(1);
    let run = setup.start();
    run.state(|state| *state == AccountState::Ready);
    run.wait("a preview", |event| match event {
        Event::Rows(_, rows) => rows.iter().all(|row| !row.preview.is_empty()).then_some(()),
        _ => None,
    });
    drop(run);
    setup.to.fake.deliver("INBOX", raw(2));
    setup.to.fake.lock().drop_on = Some("select Trash".into());
    let new = setup.start().wait("new mail", |event| match event {
        Event::NewMail(new) => Some(new),
        _ => None,
    });
    assert_eq!((new.len(), new[0].text.as_str()), (1, "mail 2"));
}
