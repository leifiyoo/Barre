//! Makes sure that Barre runs once. A second start hands over what it was asked
//! to open, through a socket that only this user can reach, and ends.

use std::fs::{self, DirBuilder, File, OpenOptions, TryLockError};
use std::io::{self, Read, Write};
use std::net::Shutdown;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use std::{env, str};

/// Longer than any path or address that Barre reads.
const LONGEST: usize = 128 * 1024;
/// The first Barre may still be starting.
const PATIENCE: Duration = Duration::from_secs(5);

pub enum Start {
    /// Nobody else runs. Keep it until the end.
    First(Instance),
    /// Another Barre took it over.
    HandedOver,
    /// Another Barre runs but does not answer.
    NoAnswer,
}

/// Hears of later starts. Dropping it lets another Barre start.
pub struct Instance {
    socket: PathBuf,
    ending: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
    /// The system takes the lock back when the program ends, also after a crash.
    _alone: Option<File>,
}

/// `name` is the same for all that must not run side by side. `asked` runs on a
/// thread of its own with what later starts hand over. Any program of the user
/// can send that, so it is checked like a file from a stranger.
pub fn start(name: &str, given: &str, asked: impl Fn(String) + Send + 'static) -> Start {
    let ending = Arc::new(AtomicBool::new(false));
    // Without a folder or a socket Barre runs all the same, only twice if asked.
    let alone = |socket, thread, lock| {
        Start::First(Instance {
            socket,
            ending: ending.clone(),
            thread,
            _alone: lock,
        })
    };
    let Some(folder) = folder() else {
        return alone(PathBuf::new(), None, None);
    };
    let socket = folder.join(format!("{name}.sock"));
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .mode(0o600)
        .open(folder.join(format!("{name}.lock")));
    let Ok(lock) = lock else {
        return alone(socket, None, None);
    };
    match lock.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => {
            return match hand_over(&socket, given) {
                true => Start::HandedOver,
                false => Start::NoAnswer,
            };
        }
        Err(TryLockError::Error(_)) => return alone(socket, None, None),
    }
    // Left behind by a Barre that crashed. The lock says that nobody uses it.
    let _ = fs::remove_file(&socket);
    let thread = UnixListener::bind(&socket).ok().and_then(|listener| {
        let ending = ending.clone();
        thread::Builder::new()
            .name("instance".into())
            .spawn(move || listen(&listener, &ending, &asked))
            .ok()
    });
    alone(socket, thread, Some(lock))
}

impl Drop for Instance {
    fn drop(&mut self) {
        self.ending.store(true, Ordering::SeqCst);
        // Wakes the thread, which then ends.
        if UnixStream::connect(&self.socket).is_ok()
            && let Some(thread) = self.thread.take()
        {
            // A panic there was reported already.
            let _ = thread.join();
        }
        if self._alone.is_some() {
            let _ = fs::remove_file(&self.socket);
        }
    }
}

/// A folder that no other user can write to or read.
fn folder() -> Option<PathBuf> {
    let runtime = env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
    let folder = match runtime.filter(|path| path.is_absolute()) {
        Some(runtime) => runtime.join("barre"),
        None => PathBuf::from(env::var_os("HOME")?).join(".barre-run"),
    };
    match DirBuilder::new().mode(0o700).create(&folder) {
        Err(error) if error.kind() != io::ErrorKind::AlreadyExists => return None,
        _ => {}
    }
    let found = fs::symlink_metadata(&folder).ok()?;
    let ours = found.is_dir()
        && found.uid() == rustix::process::getuid().as_raw()
        && found.mode() & 0o077 == 0;
    ours.then_some(folder)
}

fn listen(listener: &UnixListener, ending: &AtomicBool, asked: &dyn Fn(String)) {
    for stream in listener.incoming() {
        if ending.load(Ordering::SeqCst) {
            return;
        }
        let Ok(mut stream) = stream else {
            return;
        };
        if let Some(text) = text_in(&mut stream) {
            asked(text);
            // Fails if the other one gave up.
            let _ = stream.write_all(&[1]);
        }
    }
}

fn text_in(stream: &mut UnixStream) -> Option<String> {
    stream.set_read_timeout(Some(PATIENCE)).ok()?;
    let mut bytes = Vec::new();
    let most = u64::try_from(LONGEST).ok()? + 1;
    stream.take(most).read_to_end(&mut bytes).ok()?;
    if bytes.len() > LONGEST {
        return None;
    }
    str::from_utf8(&bytes).ok().map(ToOwned::to_owned)
}

fn hand_over(socket: &Path, given: &str) -> bool {
    let end = Instant::now() + PATIENCE;
    let mut stream = loop {
        match UnixStream::connect(socket) {
            Ok(stream) => break stream,
            Err(_) if Instant::now() < end => thread::sleep(Duration::from_millis(50)),
            Err(_) => return false,
        }
    };
    let mut taken = [0];
    stream.set_read_timeout(Some(PATIENCE)).is_ok()
        && stream.set_write_timeout(Some(PATIENCE)).is_ok()
        && stream.write_all(given.as_bytes()).is_ok()
        && stream.shutdown(Shutdown::Write).is_ok()
        && stream.read_exact(&mut taken).is_ok()
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;

    #[test]
    fn a_second_start_hands_its_argument_to_the_first() {
        let name = format!("BarreTest{}", std::process::id());
        let (tell, told) = mpsc::channel();
        let Start::First(first) = start(&name, "", move |given| tell.send(given).unwrap()) else {
            panic!("somebody else runs");
        };
        for given in ["mailto:mia@example.com", "/home/Grüße/a.eml", ""] {
            assert!(matches!(start(&name, given, |_| {}), Start::HandedOver));
            assert_eq!(told.recv_timeout(PATIENCE).unwrap(), given);
        }
        let long = "a".repeat(LONGEST + 1);
        assert!(matches!(start(&name, &long, |_| {}), Start::NoAnswer));
        assert!(told.try_recv().is_err());
        drop(first);
        assert!(matches!(start(&name, "", |_| {}), Start::First(_)));
    }
}
