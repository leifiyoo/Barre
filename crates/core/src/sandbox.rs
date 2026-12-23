//! Asks the worker process. All mail from strangers is read there, never in the
//! process of Barre.

use std::io::BufWriter;
use std::path::PathBuf;
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::thread;
use std::time::Duration;

use barre_mime::{
    Bitmap, ImageError, Message, ParseError, ParseOptions, Risk, name_risk, safe_file_name,
};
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

/// Starts one process for each request, which takes about 10 ms. A mail that took
/// over its process cannot touch the next mail then.
///
/// All calls block, so they never run on the UI thread.
pub struct Worker {
    program: PathBuf,
    patience: Duration,
}

impl Worker {
    /// `program` is `barre-worker.exe`.
    pub fn new(program: PathBuf) -> Self {
        Self {
            program,
            patience: PATIENCE,
        }
    }

    #[must_use]
    pub fn with_patience(mut self, patience: Duration) -> Self {
        self.patience = patience;
        self
    }

    pub fn parse(&self, raw: Vec<u8>, options: ParseOptions) -> Result<Message, WorkerError> {
        match self.ask(Request::Parse { raw, options })? {
            Response::Message(message) => Ok(check_files(*message)),
            other => Err(refusal(other)),
        }
    }

    pub fn attachment(&self, raw: Vec<u8>, part: u32) -> Result<Vec<u8>, WorkerError> {
        match self.ask(Request::Attachment { raw, part })? {
            Response::File(bytes) => Ok(bytes),
            other => Err(refusal(other)),
        }
    }

    pub fn image(&self, bytes: Vec<u8>) -> Result<Bitmap, WorkerError> {
        match self.ask(Request::Image(bytes))? {
            Response::Bitmap(bitmap) if is_whole(&bitmap) => Ok(bitmap),
            other => Err(refusal(other)),
        }
    }

    fn ask(&self, request: Request) -> Result<Response, WorkerError> {
        let refused = |error: String| WorkerError::Start(error);
        // Dropping it ends the process, whatever happens below.
        let (_process, pipes) =
            Sandboxed::start(&self.program).map_err(|error| refused(error.to_string()))?;
        let (done, answer) = channel();
        // Pipes have no time limit, so another thread waits for them. It ends
        // when the process does, because the pipes break then.
        thread::Builder::new()
            .name("worker pipes".into())
            .spawn(move || done.send(talk(pipes, request)))
            .map_err(|error| refused(error.to_string()))?;
        match answer.recv_timeout(self.patience) {
            Ok(Ok(answer)) => Ok(answer),
            Ok(Err(FrameError::TooLarge)) => Err(WorkerError::TooLarge),
            Ok(Err(_)) | Err(RecvTimeoutError::Disconnected) => Err(WorkerError::Crashed),
            Err(RecvTimeoutError::Timeout) => Err(WorkerError::TooSlow),
        }
    }
}

/// Reads mail. Tests use one that needs no process.
pub trait Reader: Send + Sync {
    fn parse(&self, raw: Vec<u8>, options: ParseOptions) -> Result<Message, WorkerError>;
    fn attachment(&self, raw: Vec<u8>, part: u32) -> Result<Vec<u8>, WorkerError>;
    fn image(&self, bytes: Vec<u8>) -> Result<Bitmap, WorkerError>;
}

impl Reader for Worker {
    fn parse(&self, raw: Vec<u8>, options: ParseOptions) -> Result<Message, WorkerError> {
        self.parse(raw, options)
    }

    fn attachment(&self, raw: Vec<u8>, part: u32) -> Result<Vec<u8>, WorkerError> {
        self.attachment(raw, part)
    }

    fn image(&self, bytes: Vec<u8>) -> Result<Bitmap, WorkerError> {
        self.image(bytes)
    }
}

/// The worker judged the names already. A mail that took it over could claim
/// that a program is a picture.
fn check_files(mut message: Message) -> Message {
    for file in &mut message.attachments {
        file.name = safe_file_name(&file.name);
        if name_risk(&file.name) == Risk::Executable {
            file.risk = Risk::Executable;
        }
    }
    message
}

/// An answer that does not fit the question is as bad as none.
fn refusal(answer: Response) -> WorkerError {
    match answer {
        Response::ParseFailed(error) => error.into(),
        Response::ImageFailed(error) => error.into(),
        _ => WorkerError::Crashed,
    }
}

fn is_whole(bitmap: &Bitmap) -> bool {
    let pixels = u64::from(bitmap.width) * u64::from(bitmap.height);
    pixels > 0 && pixels.checked_mul(4) == Some(bitmap.rgba.len() as u64)
}

fn talk(pipes: Pipes, request: Request) -> Result<Response, FrameError> {
    let Pipes { input, mut output } = pipes;
    let most = match request {
        Request::Parse { .. } => LARGEST_MESSAGE,
        _ => LARGEST_FRAME,
    };
    write(&mut BufWriter::new(input), &request)?;
    // The mail can be large, and the worker has it now.
    drop(request);
    read(&mut output, most)?.ok_or(FrameError::Damaged)
}

#[cfg(test)]
mod tests {
    use barre_mime::Attachment;

    use super::*;

    #[test]
    fn names_from_the_worker_are_checked_again() {
        let file = |name: &str| Attachment {
            part: 1,
            name: name.into(),
            mime: "image/png".into(),
            size: 1,
            risk: Risk::Normal,
        };
        let message = check_files(Message {
            attachments: vec![file("..\\start\\run.exe"), file("photo.png")],
            ..Message::default()
        });
        let [bad, good] = message.attachments.as_slice() else {
            panic!("a file is missing");
        };
        assert_eq!((bad.name.as_str(), bad.risk), ("run.exe", Risk::Executable));
        assert_eq!((good.name.as_str(), good.risk), ("photo.png", Risk::Normal));
    }
}
