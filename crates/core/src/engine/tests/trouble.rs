use super::*;

/// Some servers close the second connection without a word.
#[test]
fn a_server_that_allows_one_connection_still_works() {
    let mut setup = Setup::new(30);
    setup.to.most = 1;
    let run = setup.start();
    run.wait("all previews", |event| match event {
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
        while !run.error().contains("not on this computer") {}
    }
    assert_eq!(sign_ins(), 1);
}
