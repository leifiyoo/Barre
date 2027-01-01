use std::fs::File;

use super::*;

const MAIL: &[u8] = b"Subject: The meeting is in room 17\r\n\r\nBring the keys.";

fn files(folder: &Path, key: u8) -> MailFiles {
    MailFiles::new(folder.into(), &DbKey::from_bytes(&[key; 32])).unwrap()
}

#[test]
fn a_message_that_cannot_be_written_leaves_nothing_behind() {
    let dir = tempfile::tempdir().unwrap();
    let files = files(dir.path(), 1);
    // No file can take the place of a folder.
    fs::create_dir_all(files.path(MessageId(7))).unwrap();
    files.write(MessageId(7), MAIL).unwrap_err();
    assert_eq!(fs::read_dir(dir.path().join("07")).unwrap().count(), 1);
}

#[test]
fn a_message_comes_back_and_is_not_readable_on_disk() {
    let dir = tempfile::tempdir().unwrap();
    let files = files(dir.path(), 1);
    files.write(MessageId(7), b"old").unwrap();
    files.write(MessageId(7), MAIL).unwrap();
    assert_eq!(files.read(MessageId(7)).unwrap().unwrap(), MAIL);
    assert!(files.read(MessageId(8)).unwrap().is_none());
    let on_disk = fs::read(files.path(MessageId(7))).unwrap();
    for word in [&b"meeting"[..], b"keys", b"Subject"] {
        assert!(!on_disk.windows(word.len()).any(|part| part == word));
    }
}

#[test]
fn concurrent_replacements_leave_one_whole_message() {
    let dir = tempfile::tempdir().unwrap();
    let files = files(dir.path(), 1);
    let id = MessageId(7);
    let writers = std::sync::Barrier::new(8);
    std::thread::scope(|scope| {
        for byte in 0..8 {
            let (files, writers) = (&files, &writers);
            scope.spawn(move || {
                writers.wait();
                files.write(id, &vec![byte; 131_072]).unwrap();
            });
        }
    });
    let mail = files.read(id).unwrap().unwrap();
    assert_eq!(mail.len(), 131_072);
    assert!(mail.iter().all(|byte| *byte == mail[0]));
    assert_eq!(fs::read_dir(dir.path().join("07")).unwrap().count(), 1);
}

#[test]
fn an_oversized_cache_file_is_refused_without_loading_it() {
    let dir = tempfile::tempdir().unwrap();
    let files = files(dir.path(), 1);
    let id = MessageId(7);
    files.write(id, MAIL).unwrap();
    File::options()
        .write(true)
        .open(files.path(id))
        .unwrap()
        .set_len(MAX_FILE + 1)
        .unwrap();
    assert!(matches!(files.read(id), Err(StoreError::FileDamaged)));
}

#[cfg(unix)]
#[test]
fn cache_operations_skip_a_linked_shard() {
    let dir = tempfile::tempdir().unwrap();
    let files = files(&dir.path().join("cache"), 1);
    let neighbor = dir.path().join("neighbor");
    fs::create_dir(&neighbor).unwrap();
    fs::write(neighbor.join("8.mail"), b"keep").unwrap();
    std::os::unix::fs::symlink(&neighbor, files.folder.join("08")).unwrap();
    let id = MessageId(8);
    assert!(files.read(id).is_err());
    assert!(files.write(id, b"fixture").is_err());
    files.remove(id);
    files.sweep(|_| Ok(false)).unwrap();
    assert_eq!(fs::read(neighbor.join("8.mail")).unwrap(), b"keep");
}

#[test]
fn a_changed_byte_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let files = files(dir.path(), 1);
    files.write(MessageId(7), MAIL).unwrap();
    let path = files.path(MessageId(7));
    let good = fs::read(&path).unwrap();
    for at in [0, 5, 40, good.len() - 1] {
        let mut bad = good.clone();
        bad[at] ^= 1;
        fs::write(&path, bad).unwrap();
        let error = files.read(MessageId(7)).unwrap_err();
        assert!(matches!(error, StoreError::FileDamaged), "byte {at}");
    }
    for length in [0, 1, 20, 30] {
        fs::write(&path, &good[..length]).unwrap();
        assert!(files.read(MessageId(7)).is_err(), "length {length}");
    }
}

#[test]
fn a_file_belongs_to_one_message_and_one_key() {
    let dir = tempfile::tempdir().unwrap();
    let mine = files(dir.path(), 1);
    mine.write(MessageId(7), MAIL).unwrap();
    fs::create_dir_all(mine.path(MessageId(8)).parent().unwrap()).unwrap();
    fs::copy(mine.path(MessageId(7)), mine.path(MessageId(8))).unwrap();
    assert!(mine.read(MessageId(8)).is_err());
    assert!(files(dir.path(), 2).read(MessageId(7)).is_err());
}

#[cfg(unix)]
#[test]
fn the_cache_root_cannot_be_a_link() {
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().join("real");
    fs::create_dir(&real).unwrap();
    let alias = dir.path().join("alias");
    std::os::unix::fs::symlink(&real, &alias).unwrap();
    let key = DbKey::from_bytes(&[1; 32]);
    assert!(MailFiles::new(alias, &key).is_err());
}
