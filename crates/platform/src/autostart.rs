//! Starts Barre when the user signs in to Windows.

use std::io;
use std::path::Path;

use windows_registry::CURRENT_USER;

use crate::mail_app::unless_missing;

/// Windows starts what stands here, for this user only.
const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const NAME: &str = "Barre";

/// Only macOS says whether the user turned it off.
pub fn blocked() -> bool {
    false
}

pub fn open_settings() {}

/// Only macOS runs a program from a place that goes away.
pub fn misplaced(_program: &Path) -> bool {
    false
}

/// Starts `program` with `argument` at every sign-in.
pub fn enable(program: &Path, argument: &str) -> io::Result<()> {
    write(RUN, program, argument)
}

/// Fine if there was nothing to take back.
pub fn disable() -> io::Result<()> {
    remove(RUN)
}

fn write(key: &str, program: &Path, argument: &str) -> io::Result<()> {
    let command = format!("\"{}\" {argument}", program.display());
    let done = CURRENT_USER
        .create(key)
        .and_then(|key| key.set_string(NAME, &command));
    done.map_err(|error| io::Error::other(error.message()))
}

fn remove(key: &str) -> io::Result<()> {
    let done = CURRENT_USER
        .create(key)
        .and_then(|key| unless_missing(key.remove_value(NAME)));
    done.map_err(|error| io::Error::other(error.message()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_is_written_and_taken_back() {
        let place = format!("Software\\BarreTestRun{}", std::process::id());
        let program = Path::new("C:\\Program Files\\Barre\\barre.exe");
        write(&place, program, "--background").unwrap();
        let command = CURRENT_USER.open(&place).unwrap().get_string(NAME);
        let gone = [remove(&place), remove(&place)];
        let left = CURRENT_USER.open(&place).unwrap().get_string(NAME);
        CURRENT_USER.remove_tree(&place).unwrap();
        assert_eq!(
            command.unwrap(),
            "\"C:\\Program Files\\Barre\\barre.exe\" --background"
        );
        assert!(gone.iter().all(Result::is_ok), "{gone:?}");
        assert!(left.is_err());
    }
}
