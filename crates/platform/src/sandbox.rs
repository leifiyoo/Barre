//! Starts a program that can do nothing but compute.
//!
//! It runs as a less privileged AppContainer (LPAC) without capabilities. Such a
//! process reaches no network, no file of the user and no keyring. It talks to
//! us through two pipes.

mod container;
mod job;
mod spawn;
mod token;

use std::io::{self, PipeReader, PipeWriter};
use std::os::windows::io::{AsRawHandle, OwnedHandle};
use std::path::Path;

use thiserror::Error;
use windows::Win32::Foundation::{ERROR_ACCESS_DENIED, HANDLE};

use container::Container;
use job::Job;

#[derive(Debug, Error)]
pub enum SandboxError {
    #[error("Windows refused to start it: {0}")]
    Windows(#[from] windows::core::Error),
    #[error("the pipe could not be opened: {0}")]
    Pipe(#[from] io::Error),
    /// It never ran a single instruction then.
    #[error("Windows started it with too many rights")]
    NotContained,
}

/// A program in the sandbox. It ends when this is dropped, or when we end.
pub struct Sandboxed {
    job: Job,
    /// Keeps the number of the process from being used again.
    _process: OwnedHandle,
}

/// Our ends of the pipes.
pub struct Pipes {
    pub input: PipeWriter,
    pub output: PipeReader,
}

impl Sandboxed {
    pub fn start(program: &Path) -> Result<(Self, Pipes), SandboxError> {
        let container = Container::new("Barre.Worker")?;
        match Self::try_start(program, &container) {
            // A program outside of `Program Files` is closed to containers.
            Err(SandboxError::Windows(error)) if error.code() == ERROR_ACCESS_DENIED.into() => {
                container.allow_reading(program)?;
                Self::try_start(program, &container)
            }
            started => started,
        }
    }

    fn try_start(program: &Path, container: &Container) -> Result<(Self, Pipes), SandboxError> {
        let (their_input, input) = io::pipe()?;
        let (output, their_output) = io::pipe()?;
        let job = Job::new()?;
        let (their_input, their_output) = (their_input.into(), their_output.into());
        let started = spawn::suspended(program, container, &job, &their_input, &their_output)?;
        if !token::is_contained(&started.process, container.sid())? {
            // Dropping the job ends the process before it ran.
            return Err(SandboxError::NotContained);
        }
        started.resume()?;
        let sandboxed = Self {
            job,
            _process: started.process,
        };
        Ok((sandboxed, Pipes { input, output }))
    }

    /// Ends the program at once.
    pub fn kill(&self) {
        self.job.kill();
    }
}

fn raw(handle: &OwnedHandle) -> HANDLE {
    HANDLE(handle.as_raw_handle())
}
