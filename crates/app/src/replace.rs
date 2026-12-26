//! The second half of an update. Windows lets nobody write to a program that runs,
//! so a copy of Barre waits until Barre has ended, runs the installer and starts
//! the new Barre.

use std::fs::File;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};
use std::{io, thread};

/// Barre may still be saving a draft.
const PATIENCE: Duration = Duration::from_secs(30);

/// Copies this program beside `setup` and lets the copy do the rest. This program
/// has to end then.
#[cfg(windows)]
pub fn start(setup: &Path) -> io::Result<()> {
    let program = std::env::current_exe()?;
    let copy = setup.with_file_name("barre-update.exe");
    std::fs::copy(&program, &copy)?;
    let mut command = Command::new(copy);
    command.arg("--install-update").arg(setup).arg(&program);
    beside(&mut command, setup).spawn()?;
    Ok(())
}

/// What the copy does. False if Barre is as it was before.
pub fn run(setup: &Path, program: &Path) -> bool {
    replace(setup, program, PATIENCE)
}

/// Waits for `program` to end, runs `setup` and starts `program` again.
fn replace(setup: &Path, program: &Path, patience: Duration) -> bool {
    let installed = ends(program, patience) && install(setup);
    let mut command = Command::new(program);
    if !installed {
        command.arg("--update-failed");
    }
    // Nobody is left to hear of an error. The user starts Barre by hand then.
    let _ = beside(&mut command, program).spawn();
    installed
}

/// Windows does not let anybody rename a folder that a program works in.
fn beside<'a>(command: &'a mut Command, file: &Path) -> &'a mut Command {
    match file.parent() {
        Some(folder) => command.current_dir(folder),
        None => command,
    }
}

fn install(setup: &Path) -> bool {
    let mut command = Command::new(setup);
    let status = beside(command.arg("--silent"), setup).status();
    status.is_ok_and(|status| status.success())
}

/// False if `program` still runs after `patience`.
fn ends(program: &Path, patience: Duration) -> bool {
    let since = Instant::now();
    loop {
        match File::options().write(true).open(program) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {}
            _ => return true,
        }
        if since.elapsed() > patience {
            return false;
        }
        thread::sleep(Duration::from_millis(100));
    }
}

#[cfg(test)]
#[cfg(windows)]
mod tests {
    use std::fs::{self, File};
    use std::os::windows::fs::OpenOptionsExt;
    use std::path::PathBuf;
    use std::thread;
    use std::time::Instant;

    use tempfile::TempDir;

    use super::*;

    const LONG: Duration = Duration::from_secs(5);

    /// An installer that ends with `code` and a program. Both write down how they
    /// were started.
    fn programs(code: u8) -> (TempDir, PathBuf, PathBuf) {
        let folder = tempfile::tempdir().unwrap();
        let write = |name: &str, code: u8| {
            let path = folder.path().join(format!("{name}.cmd"));
            let text = format!("@echo [%*]> \"%~dp0{name}.txt\"\r\n@exit {code}\r\n");
            fs::write(&path, text).unwrap();
            path
        };
        let (setup, program) = (write("setup", code), write("program", 0));
        (folder, setup, program)
    }

    /// What the program was started with, once it was.
    fn told(folder: &TempDir, name: &str) -> String {
        let since = Instant::now();
        loop {
            let text = fs::read_to_string(folder.path().join(name)).unwrap_or_default();
            if text.ends_with('\n') || since.elapsed() > LONG {
                return text.trim().to_owned();
            }
            thread::sleep(Duration::from_millis(20));
        }
    }

    fn hold(program: &Path) -> File {
        File::options()
            .read(true)
            .share_mode(1)
            .open(program)
            .unwrap()
    }

    #[test]
    fn the_new_program_starts_after_the_installer() {
        let (folder, setup, program) = programs(0);
        assert!(replace(&setup, &program, LONG));
        assert_eq!(told(&folder, "setup.txt"), "[--silent]");
        assert_eq!(told(&folder, "program.txt"), "[]");
    }

    #[test]
    fn the_old_program_hears_that_the_installer_gave_up() {
        let (folder, setup, program) = programs(1);
        assert!(!replace(&setup, &program, LONG));
        assert_eq!(told(&folder, "program.txt"), "[--update-failed]");
    }

    #[test]
    fn the_installer_waits_for_the_program_to_end() {
        let (folder, setup, program) = programs(0);
        let held = hold(&program);
        let early = folder.path().join("setup.txt");
        let ends = thread::spawn(move || {
            thread::sleep(Duration::from_millis(400));
            let early = early.exists();
            drop(held);
            early
        });
        assert!(replace(&setup, &program, LONG));
        assert!(!ends.join().unwrap());
        assert_eq!(told(&folder, "program.txt"), "[]");
    }

    #[test]
    fn a_program_that_does_not_end_is_not_replaced() {
        let (folder, setup, program) = programs(0);
        let held = hold(&program);
        assert!(!replace(&setup, &program, Duration::from_millis(300)));
        drop(held);
        assert_eq!(told(&folder, "program.txt"), "[--update-failed]");
        assert!(!folder.path().join("setup.txt").exists());
    }
}
