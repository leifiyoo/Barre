//! A copy of Barre that was just put on a Mac takes the place of the one before
//! it. Closing the window leaves Barre in the Dock, so without this a new copy
//! would only bring up the old one.
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{Duration, Instant, UNIX_EPOCH};
use std::{env, fs, io, thread};

use barre_platform::instance;

use crate::ask;
#[cfg(target_os = "macos")]
use crate::install::restart;

/// A mail that is being sent may take a while.
const QUITTING: Duration = Duration::from_secs(30);
/// In the data folder: which program ran last.
const RAN: &str = "ran";

/// This program as it was when it started.
static STARTED: OnceLock<String> = OnceLock::new();

/// Before the start that hands over to a Barre that runs: ends that one if it
/// came from another file than this.
pub fn take_over(data: &Path, name: &str) {
    let Some(ours) = env::current_exe()
        .ok()
        .filter(|path| app_of(path).is_some())
    else {
        return;
    };
    let Some(identity) = identity(&ours) else {
        return;
    };
    let _ = STARTED.set(identity.clone());
    let file = data.join(RAN);
    // No file: a Barre from before this one, which wrote none.
    if fs::read_to_string(&file).is_ok_and(|ran| ran == identity) {
        return;
    }
    if quit_other(name) {
        // Without it the next start only asks a running Barre to end once more.
        let _ = fs::create_dir_all(data).and_then(|()| fs::write(file, identity));
    }
}

/// True if another copy was put where this one runs from, such as a newer one
/// dragged to Applications.
pub fn replaced() -> bool {
    let (Some(started), Ok(ours)) = (STARTED.get(), env::current_exe()) else {
        return false;
    };
    // No file while a copy is under way.
    app_of(&ours).is_some() && identity(&ours).is_some_and(|now| now != *started)
}

/// Opening an app that runs only brings it up. So once it was replaced, the new
/// one is started as soon as this one has ended. True if the caller has to quit.
#[cfg(target_os = "macos")]
pub fn start_the_new_one() -> bool {
    let ours = env::current_exe().ok().filter(|_| replaced());
    let Some(app) = ours.as_deref().and_then(app_of) else {
        return false;
    };
    let open = ["-n".as_ref(), app.as_os_str()];
    restart::after_us("/usr/bin/open".as_ref(), &open).is_ok()
}

/// True once no other Barre runs.
fn quit_other(name: &str) -> bool {
    let end = Instant::now() + QUITTING;
    loop {
        match instance::start(name, ask::QUIT, |_| {}) {
            // Dropped at once, the real start follows.
            instance::Start::First(_) => return true,
            _ if Instant::now() < end => thread::sleep(Duration::from_millis(250)),
            _ => return false,
        }
    }
}

/// Changes with every copy, also with one put where the last one was.
fn identity(program: &Path) -> Option<String> {
    let found = fs::metadata(program).ok()?;
    let changed = found.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some(format!(
        "{}\n{}\n{}",
        program.display(),
        changed.as_nanos(),
        found.len()
    ))
}

/// `<app>/Contents/MacOS/barre`
fn app_of(program: &Path) -> Option<&Path> {
    let app = program.ancestors().nth(3)?;
    let inside = program.ends_with("Contents/MacOS/barre");
    (inside && app.extension().is_some_and(|ending| ending == "app")).then_some(app)
}

/// Beta 10 came with an installer that put Barre into the user's own
/// Applications folder. Once Barre was dragged to the one of the Mac, that copy
/// goes to the Trash, or two of them would stand side by side.
pub fn drop_installed_copy() {
    let home = env::var_os("HOME").map(PathBuf::from);
    let (Some(home), Ok(ours)) = (home, env::current_exe()) else {
        return;
    };
    if ours.starts_with("/Applications") && app_of(&ours).is_some() && move_to_trash(&home).is_err()
    {
        barre_core::log::note("The copy of the installer could not be moved to the Trash");
    }
}

/// Only what the installer made: its record says that the app is its own.
fn move_to_trash(home: &Path) -> io::Result<()> {
    let record = home.join("Library/Application Support/Bach/uninstallers/Barre");
    if !record.is_dir() {
        return Ok(());
    }
    let app = home.join("Applications/Barre.app");
    if app.is_dir() {
        let trash = home.join(".Trash");
        fs::create_dir_all(&trash)?;
        let stamp = UNIX_EPOCH.elapsed().map_or(0, |since| since.as_secs());
        fs::rename(&app, trash.join(format!("Barre {stamp}.app")))?;
    }
    // The record only, never its program: that one would delete the mail.
    fs::remove_dir_all(record)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_program_inside_of_an_app_counts() {
        let inside = Path::new("/Applications/Barre.app/Contents/MacOS/barre");
        assert_eq!(app_of(inside), Some(Path::new("/Applications/Barre.app")));
        assert!(app_of(Path::new("/a/target/release/barre")).is_none());
    }

    #[test]
    fn a_new_file_in_the_same_place_is_another_program() {
        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().join("barre");
        fs::write(&program, "old").unwrap();
        let old = identity(&program).unwrap();
        assert_eq!(identity(&program).unwrap(), old);
        fs::write(&program, "newer").unwrap();
        assert_ne!(identity(&program).unwrap(), old);
    }

    #[test]
    fn only_the_copy_of_the_installer_goes_to_the_trash() {
        let home = tempfile::tempdir().unwrap();
        let app = home.path().join("Applications/Barre.app");
        fs::create_dir_all(&app).unwrap();
        move_to_trash(home.path()).unwrap();
        assert!(app.exists(), "no record, so somebody else put it there");
        let record = home
            .path()
            .join("Library/Application Support/Bach/uninstallers/Barre");
        fs::create_dir_all(&record).unwrap();
        move_to_trash(home.path()).unwrap();
        assert!(!app.exists() && !record.exists());
        assert_eq!(fs::read_dir(home.path().join(".Trash")).unwrap().count(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn a_running_barre_is_asked_to_end() {
        use std::sync::mpsc;

        let name = format!("BarreTakeover{}", std::process::id());
        let (tell, told) = mpsc::channel();
        let instance::Start::First(old) = instance::start(&name, "", move |given| {
            let _ = tell.send(given);
        }) else {
            panic!("somebody else runs");
        };
        let quitting = thread::spawn(move || {
            assert_eq!(told.recv_timeout(QUITTING).unwrap(), ask::QUIT);
            drop(old);
        });
        assert!(quit_other(&name));
        quitting.join().unwrap();
    }
}
