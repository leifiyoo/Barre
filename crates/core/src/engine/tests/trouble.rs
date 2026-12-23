use super::*;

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
