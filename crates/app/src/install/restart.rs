//! Starts the new Barre once this one has ended. A second Barre would only hand
//! over to the first and end.

use std::ffi::OsStr;
use std::io;
use std::os::unix::process::CommandExt;
use std::process::{self, Command, Stdio};

/// Waits up to 30 seconds for the process in `$1`, then runs the rest.
const WAIT: &str = r#"n=0
while kill -0 "$1" 2>/dev/null && [ "$n" -lt 300 ]; do sleep 0.1; n=$((n + 1)); done
shift
exec "$@""#;

/// Runs `program` with `arguments` after this process has ended.
pub fn after_us(program: &OsStr, arguments: &[&OsStr]) -> io::Result<()> {
    after(process::id(), program, arguments)
}

fn after(id: u32, program: &OsStr, arguments: &[&OsStr]) -> io::Result<()> {
    Command::new("/bin/sh")
        .args(["-c", WAIT, "sh"])
        .arg(id.to_string())
        .arg(program)
        .args(arguments)
        .current_dir("/")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        // Whatever ends Barre's group, such as a closed terminal, spares it.
        .process_group(0)
        .spawn()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::thread;
    use std::time::Duration;

    use super::*;

    #[test]
    fn the_program_starts_only_after_the_other_one_ended() {
        let folder = tempfile::tempdir().unwrap();
        let made = folder.path().join("it's here");
        let mut running = Command::new("sleep").arg("1").spawn().unwrap();
        after(running.id(), "touch".as_ref(), &[made.as_os_str()]).unwrap();
        thread::sleep(Duration::from_millis(300));
        assert!(!made.exists());
        running.wait().unwrap();
        for _ in 0..100 {
            thread::sleep(Duration::from_millis(50));
            if fs::exists(&made).unwrap() {
                return;
            }
        }
        panic!("it did not start");
    }
}
