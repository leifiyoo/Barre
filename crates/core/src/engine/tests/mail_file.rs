use super::*;

const MAIL: &[u8] = b"From: Mia <mia@example.com>\r\nTo: me@example.com\r\nSubject: from disk\r\n\
    Authentication-Results: mx.google.com; dmarc=pass\r\n\
    Content-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/html\r\n\r\n\
    <p>Hi</p><img src=\"https://img.example/a.bmp\">\r\n--b\r\nContent-Type: text/plain\r\n\
    Content-Disposition: attachment; filename=\"a.txt\"\r\n\r\ninside\r\n--b--\r\n";

impl Running {
    fn open_mail(&self, path: &Path) -> (MessageId, Opened) {
        self.engine.send(Command::OpenMail(path.to_owned()));
        self.wait("a message from a file", |event| match event {
            Event::Opened(id, opened) if id.is_file() => Some((id, *opened)),
            Event::Notice(Notice::Error(error)) => panic!("{error}"),
            _ => None,
        })
    }
}

#[test]
fn a_mail_from_a_file_is_shown_and_not_kept() {
    let setup = Setup::new(1);
    let store = setup.store();
    let mut settings = store.settings().unwrap();
    settings.remote_images = crate::protocol::RemoteImages::Always;
    settings.trusted_senders = vec!["mia@example.com".into()];
    store.set_settings(&settings).unwrap();
    drop(store);
    let path = setup.dir.path().join("saved.eml");
    std::fs::write(&path, MAIL).unwrap();
    let run = setup.start();
    run.rows(1);
    let (id, opened) = run.open_mail(&path);
    assert_eq!(opened.message.headers.subject, "from disk");
    // Whoever wrote the file could have written anything into it.
    assert_eq!(
        opened.message.headers.auth,
        barre_mime::AuthResults::default()
    );
    assert!(!opened.known_sender && !opened.images_allowed);
    let part = opened.message.attachments[0].part;
    let to = setup.dir.path().join("a.txt");
    run.engine.send(Command::SaveAttachment {
        id,
        part,
        to: to.clone(),
    });
    run.done();
    assert_eq!(std::fs::read_to_string(&to).unwrap(), "inside");
    let (next, _) = run.open_mail(&path);
    assert_ne!(next, id);
    run.engine.send(Command::Show(View::AllInboxes));
    assert_eq!(run.rows(1).len(), 1);
    assert!(setup.to.web.lock().unwrap().asked.is_empty());
}

#[test]
fn a_file_that_is_no_mail_gets_a_sentence() {
    let setup = Setup::new(1);
    let run = setup.start();
    run.rows(1);
    let folder = setup.dir.path().join("folder.eml");
    std::fs::create_dir_all(&folder).unwrap();
    let gone = setup.dir.path().join("gone.eml");
    for path in [folder, gone] {
        run.engine.send(Command::OpenMail(path));
        assert_eq!(run.error(), "This file could not be read.");
    }
    let large = setup.dir.path().join("large.eml");
    let file = std::fs::File::create(&large).unwrap();
    file.set_len(barre_mime::LARGEST_MAIL as u64 + 1).unwrap();
    run.engine.send(Command::OpenMail(large));
    assert_eq!(run.error(), "This file is too large for a mail.");
}
