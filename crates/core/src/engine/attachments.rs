//! Takes one file out of a message.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use barre_mime::{ParseOptions, Risk, name_risk, safe_file_name};

use super::connect::Connect;
use super::run::Core;
use super::taken_out::{Mark, TakenOut, reason, save};
use crate::log;
use crate::protocol::{Event, MessageId, Notice};
use crate::sync::{SyncError, Vault};

/// Files that are taken out at the same time.
const MOST: usize = 4;
const GONE: &str = "It is no longer in the message.";

enum Goal {
    Save(PathBuf),
    Open(Arc<TakenOut>),
}

impl<C: Connect> Core<C> {
    pub fn save_attachment(&mut self, id: MessageId, part: u32, to: PathBuf) {
        self.take_out(id, part, Goal::Save(to));
    }

    pub fn open_attachment(&mut self, id: MessageId, part: u32) {
        self.take_out(id, part, Goal::Open(self.taken_out.clone()));
    }

    fn take_out(&mut self, id: MessageId, part: u32, goal: Goal) {
        while self.taking_out.try_join_next().is_some() {}
        if self.taking_out.len() >= MOST {
            return self.say("Barre is still busy with other files. Try again in a moment.");
        }
        let (views, events) = (self.views.clone(), self.events.clone());
        // A file that is being saved is finished before Barre ends.
        let busy = self.busy.clone();
        self.taking_out.spawn(async move {
            let work = move |views: &Vault| {
                let _busy = busy;
                match goal {
                    Goal::Save(to) => save_file(views, id, part, &to),
                    Goal::Open(folder) => open_file(views, id, part, &folder),
                }
            };
            let event = match views.run(work).await {
                Ok(event) => event,
                Err(error) => {
                    log::note(&log::describe(&error));
                    Some(Event::Notice(Notice::Error(error.to_string())))
                }
            };
            if let Some(event) = event {
                // Fails only when the window is gone.
                let _ = events.try_send(event);
            }
        });
    }
}

fn save_file(
    views: &Vault,
    id: MessageId,
    part: u32,
    to: &Path,
) -> Result<Option<Event>, SyncError> {
    let name = to.file_name().unwrap_or_default().to_string_lossy();
    let done = match content(views, id, part)? {
        Ok(bytes) => save(to, &bytes).map_err(|error| reason(&error).to_owned()),
        Err(sentence) => Err(sentence),
    };
    Ok(Some(Event::Notice(match done {
        Ok(Mark::Set) => Notice::Done(format!("Saved {name}.")),
        Ok(Mark::Missing) => Notice::Done(format!(
            "Saved {name}. This disk cannot mark it as a download, so Windows will not warn you."
        )),
        Err(why) => Notice::Error(format!("{name} was not saved. {why}")),
    })))
}

fn open_file(
    views: &Vault,
    id: MessageId,
    part: u32,
    folder: &TakenOut,
) -> Result<Option<Event>, SyncError> {
    let failed = |why: &str| Some(Event::Notice(Notice::Error(why.to_owned())));
    let raw = views.files.read(id)?;
    let message = raw.map(|raw| views.reader.parse(raw, ParseOptions::default()));
    let file = match message {
        Some(Ok(message)) => {
            let mut all = message.attachments.into_iter();
            all.find(|one| one.part == part)
        }
        Some(Err(error)) => return Ok(failed(&error.to_string())),
        None => None,
    };
    let Some(file) = file else {
        return Ok(failed(&format!("The file was not opened. {GONE}")));
    };
    let name = safe_file_name(&file.name);
    // The window never asks for it, but a double click would run it.
    if file.risk == Risk::Executable || name_risk(&name) == Risk::Executable {
        return Ok(failed("Barre does not open programs."));
    }
    let bytes = match content(views, id, part)? {
        Ok(bytes) => bytes,
        Err(why) => return Ok(failed(&format!("{name} was not opened. {why}"))),
    };
    Ok(match folder.add(&name, &bytes) {
        Ok(path) => path.map(Event::OpenFile),
        Err(error) => failed(&format!("{name} was not opened. {}", reason(&error))),
    })
}

/// The error is a sentence.
fn content(views: &Vault, id: MessageId, part: u32) -> Result<Result<Vec<u8>, String>, SyncError> {
    let Some(raw) = views.files.read(id)? else {
        return Ok(Err("The message is not on this computer.".into()));
    };
    let taken = views.reader.attachment(raw, part);
    Ok(taken.map_err(|error| match error {
        crate::sandbox::WorkerError::Parse(_) => GONE.to_owned(),
        error => error.to_string(),
    }))
}
