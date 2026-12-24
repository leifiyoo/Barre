use std::os::windows::fs::MetadataExt;

use super::*;

const READ_ONLY: u32 = 1;

fn with_files() -> Vec<u8> {
    b"Message-ID: <files@x>\r\nFrom: mia@example.com\r\nTo: me@example.com\r\nSubject: files\r\n\
      Content-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\nHi\r\n\
      --b\r\nContent-Type: text/plain\r\nContent-Disposition: attachment; filename=\"a.txt\"\r\n\r\n\
      twelve bytes\r\n--b\r\nContent-Type: text/plain\r\n\
      Content-Disposition: attachment; filename=\"b.txt.exe\"\r\n\r\nMZ\r\n--b--\r\n"
        .to_vec()
}

fn zone(file: &Path) -> String {
    let mut stream = file.as_os_str().to_owned();
    stream.push(":Zone.Identifier");
    std::fs::read_to_string(stream).unwrap()
}

impl Setup {
    fn with_attachments() -> Self {
        let setup = Self::new(0);
        setup.to.fake.deliver("INBOX", with_files());
        setup
    }

    fn taken_out(&self) -> usize {
        std::fs::read_dir(self.dir.path().join("open")).map_or(0, Iterator::count)
    }
}

impl Running {
    /// The message with its two files.
    fn files(&self) -> (MessageId, u32, u32) {
        let id = self.rows(1)[0].id;
        let files = self.opened(id).message.attachments;
        (id, files[0].part, files[1].part)
    }

    fn file(&self) -> std::path::PathBuf {
        self.wait("a file to open", |event| match event {
            Event::OpenFile(path) => Some(path),
            Event::Notice(Notice::Error(error)) => panic!("{error}"),
            _ => None,
        })
    }
}

#[test]
fn a_saved_file_says_that_it_comes_from_the_internet() {
    let setup = Setup::with_attachments();
    let run = setup.start();
    let (id, part, program) = run.files();
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join("mine.txt");
    std::fs::write(&to, "an older and longer file").unwrap();
    let save = |part, to: &Path| {
        let to = to.to_owned();
        run.engine.send(Command::SaveAttachment { id, part, to });
    };
    save(part, &to);
    assert_eq!(run.done(), "Saved mine.txt.");
    assert_eq!(std::fs::read_to_string(&to).unwrap(), "twelve bytes");
    assert!(zone(&to).contains("ZoneId=3"));
    // The window asked before.
    let exe = folder.path().join("b.exe");
    save(program, &exe);
    run.done();
    assert!(zone(&exe).contains("ZoneId=3"));
    save(part, &folder.path().join("missing").join("a.txt"));
    assert_eq!(
        run.error(),
        "a.txt was not saved. This folder does not exist."
    );
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 2);
    save(99, &to);
    assert_eq!(
        run.error(),
        "mine.txt was not saved. It is no longer in the message."
    );
    assert_eq!(std::fs::read_to_string(&to).unwrap(), "twelve bytes");
}

#[test]
fn an_opened_file_is_gone_with_barre() {
    let setup = Setup::with_attachments();
    let left = setup.dir.path().join("open").join("before");
    std::fs::create_dir_all(&left).unwrap();
    std::fs::write(left.join("secret.txt"), "from a crash").unwrap();
    let run = setup.start();
    let (id, part, _) = run.files();
    assert_eq!(setup.taken_out(), 0);
    run.engine.send(Command::OpenAttachment { id, part });
    let file = run.file();
    assert!(file.starts_with(setup.dir.path().join("open")));
    assert_eq!(file.file_name().unwrap(), "a.txt");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "twelve bytes");
    assert!(zone(&file).contains("ZoneId=3"));
    // What is typed into it would be lost.
    let attributes = std::fs::metadata(&file).unwrap().file_attributes();
    assert_eq!(attributes & READ_ONLY, READ_ONLY);
    run.engine.finish();
    drop(run);
    assert_eq!(setup.taken_out(), 0);
}

#[test]
fn a_program_is_never_opened() {
    let setup = Setup::with_attachments();
    let run = setup.start();
    let (id, _, part) = run.files();
    run.engine.send(Command::OpenAttachment { id, part });
    assert_eq!(run.error(), "Barre does not open programs.");
    assert_eq!(setup.taken_out(), 0);
}

#[test]
fn locking_takes_opened_files_away() {
    let setup = Setup::with_attachments();
    let run = setup.start();
    let (id, part, _) = run.files();
    let word = secrecy::SecretString::from("correct horse battery");
    run.engine.send(Command::SetPassphrase(Some(word)));
    run.engine.send(Command::OpenAttachment { id, part });
    run.file();
    run.engine.send(Command::Lock);
    run.wait("locked", |event| {
        matches!(event, Event::Locked).then_some(())
    });
    let end = Instant::now() + Duration::from_secs(5);
    while setup.taken_out() > 0 {
        assert!(Instant::now() < end, "the file is still there");
        std::thread::sleep(Duration::from_millis(5));
    }
}
