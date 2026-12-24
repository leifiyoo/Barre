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

/// Draws the designed mails of the demo with the real worker, away from the window.
/// The thread ends with the engine.
pub struct Painter(Sender<Job>);

impl Painter {
    /// `None` if there is no worker. The demo shows only text then.
    pub fn start(program: PathBuf, events: Events<Event>) -> Option<Self> {
        if !program.is_file() {
            return None;
        }
        let (sender, jobs) = mpsc::channel::<Job>();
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
        Some(Self(sender))
    }

    pub fn paint(&self, job: Job) {
        // Fails only if the thread is gone. The page stays empty then.
        let _ = self.0.send(job);
    }
}
