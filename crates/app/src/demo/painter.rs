use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Sender};
use std::thread;

use async_channel::Sender as Events;
use barre_core::protocol::{Event, MessageId, PageSize};
use barre_core::sandbox::{Files, Look, Worker};

pub struct Job {
    pub id: MessageId,
    pub html: String,
    pub pictures: Files,
    pub size: PageSize,
}

/// Pages of one document.
pub struct Pages {
    pub id: MessageId,
    pub part: u32,
    pub file: Vec<u8>,
    pub numbers: Range<u32>,
    pub size: PageSize,
}

/// Draws the designed mails and the documents of the demo with the real worker, away from the window.
/// The threads end with the engine.
pub struct Painter {
    mails: Sender<Job>,
    documents: Sender<Pages>,
}

impl Painter {
    /// `None` if there is no worker. The demo shows only text then.
    pub fn start(program: PathBuf, events: Events<Event>) -> Option<Self> {
        if !program.is_file() {
            return None;
        }
        let (sender, jobs) = mpsc::channel::<Job>();
        let documents = Self::start_documents(program.clone(), events.clone())?;
        let paint = move || {
            let worker = Worker::new(program);
            while let Ok(mut job) = jobs.recv() {
                // Only the last one is still wanted.
                while let Ok(newer) = jobs.try_recv() {
                    job = newer;
                }
                let look = Look {
                    width: job.size.width,
                    scale: job.size.scale,
                    strip_tracking: true,
                };
                let page = worker.draw(job.html, job.pictures, look);
                let event = Event::Page(job.id, page.ok().map(Arc::new));
                if events.try_send(event).is_err() {
                    break;
                }
            }
        };
        let thread = thread::Builder::new().name("demo pages".into());
        thread.spawn(paint).ok()?;
        Some(Self {
            mails: sender,
            documents,
        })
    }

    fn start_documents(program: PathBuf, events: Events<Event>) -> Option<Sender<Pages>> {
        let (sender, jobs) = mpsc::channel::<Pages>();
        let draw = move || {
            let worker = Worker::new(program);
            while let Ok(job) = jobs.recv() {
                let look = Look {
                    width: job.size.width,
                    scale: job.size.scale,
                    strip_tracking: false,
                };
                for number in job.numbers {
                    let sheet = worker.document(job.file.clone(), number, look);
                    let last = !matches!(&sheet, Ok(sheet) if number + 1 < sheet.pages);
                    let event = Event::Sheet {
                        id: job.id,
                        part: job.part,
                        number,
                        sheet: sheet.map(Arc::new).map_err(|error| error.to_string()),
                    };
                    if events.try_send(event).is_err() {
                        return;
                    }
                    if last {
                        break;
                    }
                }
            }
        };
        let thread = thread::Builder::new().name("demo documents".into());
        thread.spawn(draw).ok()?;
        Some(sender)
    }

    pub fn draw(&self, job: Pages) {
        // Fails only if the thread is gone. The file stays a line then.
        let _ = self.documents.send(job);
    }

    pub fn paint(&self, job: Job) {
        // Fails only if the thread is gone. The page stays empty then.
        let _ = self.mails.send(job);
    }
}
