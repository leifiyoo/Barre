//! Starts a program that can do nothing but compute.
//!
//! Unlike on Windows the program locks itself in, with [`confine`], before it
//! reads anything. It then says so, and only after that it gets the mail. It
//! reaches no network, no keyring and no file of the user, only the fonts of the
//! system. It talks to us through two pipes.

use std::io::{self, PipeReader, PipeWriter, Read};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use rustix::event::{PollFd, PollFlags, Timespec, poll};
use thiserror::Error;

#[cfg_attr(target_os = "macos", path = "sandbox/mac.rs")]
#[cfg_attr(not(target_os = "macos"), path = "sandbox/linux.rs")]
mod lock;

/// What the program writes once it is locked in.
const LOCKED: u8 = 0xB5;
const PATIENCE: Duration = Duration::from_secs(10);

/// Nothing is registered with the system.
pub fn forget_container() -> bool {
    true
}

#[derive(Debug, Error)]
pub enum SandboxError {
    #[error("the system refused to start it: {0}")]
    Pipe(#[from] io::Error),
    /// It never saw any mail then.
    #[error("this system could not lock it in")]
    NotContained,
}

/// A program in the sandbox. It ends when this is dropped, or when we end.
pub struct Sandboxed(Child);

impl Drop for Sandboxed {
    fn drop(&mut self) {
        // Both fail only if it has ended already.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Our ends of the pipes.
pub struct Pipes {
    pub input: PipeWriter,
    pub output: PipeReader,
}

impl Sandboxed {
    /// `program` has to call [`confine`] first of all.
    pub fn start(program: &Path) -> Result<(Self, Pipes), SandboxError> {
        let (their_input, input) = io::pipe()?;
        let (mut output, their_output) = io::pipe()?;
        // The command holds their ends of the pipes and is dropped at once.
        let child = Command::new(program)
            .env_clear()
            .current_dir("/")
            .stdin(Stdio::from(their_input))
            .stdout(Stdio::from(their_output))
            .stderr(Stdio::null())
            .spawn()?;
        let sandboxed = Self(child);
        if !says_locked(&mut output) {
            return Err(SandboxError::NotContained);
        }
        Ok((sandboxed, Pipes { input, output }))
    }
}

fn says_locked(output: &mut PipeReader) -> bool {
    let patience = Timespec {
        tv_sec: PATIENCE.as_secs() as _,
        tv_nsec: 0,
    };
    let mut wait = [PollFd::new(output, PollFlags::IN)];
    if !matches!(poll(&mut wait, Some(&patience)), Ok(1)) {
        return false;
    }
    let mut said = [0];
    output.read_exact(&mut said).is_ok() && said == [LOCKED]
}

/// Locks this process in for good and tells the one that started it. It has to
/// run before any other thread starts and before anything is read.
pub fn confine() -> io::Result<()> {
    lock::lock_in()?;
    let mut output = io::stdout();
    io::Write::write_all(&mut output, &[LOCKED])?;
    io::Write::flush(&mut output)
}
