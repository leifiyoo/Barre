//! Asks the worker process. All mail from strangers is read there, never in the
//! process of Barre.

use std::io::BufWriter;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use barre_mime::{Bitmap, ImageError, Message, ParseError, ParseOptions};
use barre_platform::sandbox::{Pipes, Sandboxed};
use barre_worker::{FrameError, LARGEST_FRAME, LARGEST_MESSAGE, Request, Response, read, write};
use thiserror::Error;

/// The slowest honest mail takes about a second.
const PATIENCE: Duration = Duration::from_secs(10);

#[derive(Debug, Error)]
pub enum WorkerError {
    #[error("Barre could not start the process that reads messages: {0}.")]
    Start(String),
    #[error("This message could not be read. It may be damaged.")]
    Crashed,
    #[error("Reading this message took too long.")]
    TooSlow,
    #[error("This file is too large.")]
    TooLarge,
    #[error(transparent)]
    Parse(#[from] ParseError),
    #[error(transparent)]
    Image(#[from] ImageError),
}

/// The worker process. It starts with the first request and again after a crash.
/// All calls block, so they never run on the UI thread.
pub struct Worker {
    program: PathBuf,
    patience: Duration,
    running: Mutex<Option<Running>>,
}

impl Worker {
    /// `program` is `barre-worker.exe`.
    pub fn new(program: PathBuf) -> Self {
        Self {
            program,
            patience: PATIENCE,
            running: Mutex::new(None),
        }
    }

    #[must_use]
    pub fn with_patience(mut self, patience: Duration) -> Self {
        self.patience = patience;
        self
    }

    pub fn parse(&self, raw: Vec<u8>, options: ParseOptions) -> Result<Message, WorkerError> {
        self.ask(Request::Parse { raw, options }, |answer| match answer {
            Response::Message(message) => Some(*message),
            _ => None,
        })
    }

    pub fn attachment(&self, raw: Vec<u8>, part: u32) -> Result<Vec<u8>, WorkerError> {
        self.ask(Request::Attachment { raw, part }, |answer| match answer {
            Response::File(bytes) => Some(bytes),
            _ => None,
        })
    }

    pub fn image(&self, bytes: Vec<u8>) -> Result<Bitmap, WorkerError> {
        self.ask(Request::Image(bytes), |answer| match answer {
            Response::Bitmap(bitmap) if is_whole(&bitmap) => Some(bitmap),
            _ => None,
        })
    }

    /// One request at a time. `pick` takes the answer that fits the question.
    /// A worker that answers something else is not trusted any more.
    fn ask<T>(
        &self,
        request: Request,
        pick: impl FnOnce(Response) -> Option<T>,
    ) -> Result<T, WorkerError> {
        let mut slot = self.running.lock().unwrap_or_else(PoisonError::into_inner);
        let running = match slot.take() {
            Some(running) => running,
            None => Running::start(&self.program)?,
        };
        let answer = running.ask(request, self.patience);
        // Everything but an answer drops `running`, which ends the process.
        let picked = match answer? {
            Response::ParseFailed(error) => Err(error.into()),
            Response::ImageFailed(error) => Err(error.into()),
            answer => Ok(pick(answer).ok_or(WorkerError::Crashed)?),
        };
        *slot = Some(running);
        picked
    }
}

fn is_whole(bitmap: &Bitmap) -> bool {
    let pixels = u64::from(bitmap.width) * u64::from(bitmap.height);
    pixels > 0 && pixels.checked_mul(4) == Some(bitmap.rgba.len() as u64)
}

struct Running {
    process: Sandboxed,
    requests: Sender<Request>,
    answers: Receiver<Result<Response, FrameError>>,
}

impl Running {
    fn start(program: &std::path::Path) -> Result<Self, WorkerError> {
        let refused = |error: String| WorkerError::Start(error);
        let (process, pipes) =
            Sandboxed::start(program).map_err(|error| refused(error.to_string()))?;
        let (requests, todo) = channel();
        let (done, answers) = channel();
        // Pipes have no time limit, so another thread waits for them. It ends
        // when the process does, because the pipes break then.
        thread::Builder::new()
            .name("worker pipes".into())
            .spawn(move || talk(pipes, &todo, &done))
            .map_err(|error| refused(error.to_string()))?;
        Ok(Self {
            process,
            requests,
            answers,
        })
    }

    fn ask(&self, request: Request, patience: Duration) -> Result<Response, WorkerError> {
        self.requests
            .send(request)
            .map_err(|_| WorkerError::Crashed)?;
        match self.answers.recv_timeout(patience) {
            Ok(Ok(answer)) => Ok(answer),
            Ok(Err(FrameError::TooLarge)) => Err(WorkerError::TooLarge),
            Ok(Err(_)) | Err(RecvTimeoutError::Disconnected) => Err(WorkerError::Crashed),
            Err(RecvTimeoutError::Timeout) => Err(WorkerError::TooSlow),
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.process.kill();
    }
}

fn talk(pipes: Pipes, todo: &Receiver<Request>, done: &Sender<Result<Response, FrameError>>) {
    let Pipes { input, mut output } = pipes;
    let mut input = BufWriter::new(input);
    for request in todo {
        let most = match request {
            Request::Parse { .. } => LARGEST_MESSAGE,
            _ => LARGEST_FRAME,
        };
        let answer = write(&mut input, &request).and_then(|()| {
            // The mail can be large, and the worker has it now.
            drop(request);
            read(&mut output, most)?.ok_or(FrameError::Damaged)
        });
        let failed = answer.is_err();
        if done.send(answer).is_err() || failed {
            return;
        }
    }
}
