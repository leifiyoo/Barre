//! What the uninstaller calls before it deletes the program.

use barre_i18n::{key, t, tf};
use std::path::Path;
use std::time::{Duration, Instant};
use std::{fs, io, thread};

use barre_core::engine::delete_all_data;
use barre_core::secrets::{SecretStore, SystemSecrets};
use barre_core::update;
use barre_platform::{autostart, instance, mail_app, notify, process, sandbox};

use crate::ask;
use crate::places;
use crate::shell::APP_ID;

/// A mail that is being sent may take a while.
const QUITTING: Duration = Duration::from_secs(30);

const QUESTION: &str = key(
    "Also delete your accounts, mail and settings from this computer?\n\n\
Mail on the server stays. Drafts and mail in the outbox that are not on the server yet are lost.",
);

/// Takes Barre out of Windows. The mail stays unless the user says otherwise after
/// `ask`, so that a later installation finds it. The error is a sentence for the
/// user.
pub fn uninstall(ask: bool) -> Result<(), String> {
    // Two at once would write what the other one deletes.
    let _alone = alone()?;
    let data = places::places().ok_or(t("The system names no folder for its data."))?;
    delete_copies(&data.data)?;
    let entries = remove_entries();
    // Last, because the uninstaller ends this program if nobody answers.
    if ask && process::ask("Barre", t(QUESTION)) {
        // The uninstaller only writes down what went wrong here.
        delete_data(&data.data, &SystemSecrets::new())
            .inspect_err(|error| process::tell("Barre", error))?;
    }
    entries
}

/// Asks a Barre that runs next to the clock to end, and waits for it.
fn alone() -> Result<instance::Instance, String> {
    let end = Instant::now() + QUITTING;
    loop {
        match instance::start("Barre", ask::QUIT, |_| {}) {
            instance::Start::First(alone) => return Ok(alone),
            _ if Instant::now() < end => thread::sleep(Duration::from_millis(250)),
            _ => return Err(t("Barre is still running. Close it first.").into()),
        }
    }
}

fn remove_entries() -> Result<(), String> {
    let left = [
        mail_app::unregister().is_err().then_some(t("the mail app")),
        autostart::disable()
            .is_err()
            .then_some(t("the start at sign-in")),
        notify::forget(APP_ID)
            .is_err()
            .then_some(t("the notifications")),
        (!sandbox::forget_container()).then_some(t("the sandbox")),
    ];
    let left: Vec<_> = left.into_iter().flatten().collect();
    match left.as_slice() {
        [] => Ok(()),
        left => Err(tf(
            "The system kept the entry of {what}.",
            &[("what", &left.join(", "))],
        )),
    }
}

/// Installers, and attachments that lie there unencrypted after a crash. No later
/// start would delete them.
fn delete_copies(data: &Path) -> Result<(), String> {
    for name in ["update", "update-quit", "open"] {
        update::clear(&data.join(name)).map_err(failed)?;
    }
    Ok(())
}

fn failed(error: io::Error) -> String {
    tf(
        "A folder of Barre could not be deleted: {error}",
        &[("error", &error.to_string())],
    )
}

fn delete_data(data: &Path, secrets: &dyn SecretStore) -> Result<(), String> {
    delete_all_data(data, secrets)?;
    // The engine deletes only a log that it writes itself.
    update::clear(&data.join("log")).map_err(failed)?;
    for name in ["window", "ran", "notification.png"] {
        match fs::remove_file(data.join(name)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(failed(error)),
            _ => {}
        }
    }
    match fs::remove_dir(data) {
        // Files of somebody else stay.
        Err(error) if error.kind() == io::ErrorKind::DirectoryNotEmpty => Ok(()),
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(failed(error)),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use barre_core::secrets::MemorySecrets;

    use super::*;

    #[test]
    fn only_what_barre_wrote_is_deleted() {
        let folder = tempfile::tempdir().unwrap();
        let data = folder.path().join("Barre");
        let secrets = MemorySecrets::default();
        for with_other in [false, true] {
            for name in ["mail", "update", "log", "open"] {
                fs::create_dir_all(data.join(name)).unwrap();
            }
            fs::write(data.join("mail.db"), "x").unwrap();
            fs::write(data.join("window"), "x").unwrap();
            fs::write(data.join("update/a.exe"), "x").unwrap();
            secrets.set("database-key", &[1; 32]).unwrap();
            if with_other {
                fs::write(data.join("notes.txt"), "mine").unwrap();
            }
            delete_copies(&data).unwrap();
            assert!(!data.join("open").exists() && !data.join("update").exists());
            assert!(data.join("mail.db").exists() && data.join("log").exists());
            delete_data(&data, &secrets).unwrap();
            assert!(secrets.get("database-key").unwrap().is_none());
            assert_eq!(data.exists(), with_other);
        }
        assert_eq!(fs::read_dir(&data).unwrap().count(), 1);
        // Nothing was ever stored.
        delete_data(&folder.path().join("missing"), &secrets).unwrap();
    }
}
