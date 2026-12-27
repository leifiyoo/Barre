//! Takes one file out of a message.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use barre_mime::{Attachment, ParseOptions, Risk, name_risk, safe_file_name};

use super::connect::Connect;
use super::run::Core;
use super::taken_out::{Mark, TakenOut, reason, save, save_new};
use crate::log;
use crate::protocol::{Event, MessageId, Notice};
use crate::sync::{SyncError, Vault};

/// Files that are taken out at the same time.
const MOST: usize = 4;
const GONE: &str = "It is no longer in the message.";

enum Goal {
    Save(PathBuf),
    Open(Arc<TakenOut>),
    /// Some of the files, into a folder.
    SaveAll(Vec<u32>, PathBuf),
    /// The whole mail.
    Mail(PathBuf),
}

impl<C: Connect> Core<C> {
    pub fn save_attachment(&mut self, id: MessageId, part: u32, to: PathBuf) {
        self.take_out(id, part, Goal::Save(to));
    }

    pub fn save_mail(&mut self, id: MessageId, to: PathBuf) {
        // The part says nothing here.
        self.take_out(id, 0, Goal::Mail(to));
    }

    pub fn save_attachments(&mut self, id: MessageId, parts: Vec<u32>, folder: PathBuf) {
        // The part says nothing here: the goal has them all.
        self.take_out(id, 0, Goal::SaveAll(parts, folder));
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
                    Goal::SaveAll(parts, folder) => save_all(views, id, &parts, &folder),
                    Goal::Mail(to) => save_mail(views, id, &to),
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
    let done = match content(views, id, part)? {
        Ok(bytes) => save(to, &bytes).map_err(|error| reason(&error).to_owned()),
        Err(sentence) => Err(sentence),
    };
    Ok(Some(saved(to, done)))
}

fn save_mail(views: &Vault, id: MessageId, to: &Path) -> Result<Option<Event>, SyncError> {
    match views.raw(id)? {
        Some(raw) => Ok(Some(saved(
            to,
            save(to, &raw).map_err(|e| reason(&e).to_owned()),
        ))),
        None => Ok(Some(Event::Notice(Notice::Error(
            "This mail is not on this computer. Open it and try again.".into(),
        )))),
    }
}

/// What the user is told after one file was saved.
fn saved(to: &Path, done: Result<Mark, String>) -> Event {
    let name = to.file_name().unwrap_or_default().to_string_lossy();
    Event::Notice(match done {
        Ok(Mark::Set) => Notice::Done(format!("Saved {name}.")),
        Ok(Mark::Missing) => Notice::Done(format!(
            "Saved {name}. This disk cannot mark it as a download, so your computer will not warn you."
        )),
        Err(why) => Notice::Error(format!("{name} was not saved. {why}")),
    })
}

fn save_all(
    views: &Vault,
    id: MessageId,
    parts: &[u32],
    folder: &Path,
) -> Result<Option<Event>, SyncError> {
    let failed = |why: String| Some(Event::Notice(Notice::Error(why)));
    let files = match attached(views, id)? {
        Ok(files) => files,
        Err(why) => return Ok(failed(format!("No file was saved. {why}"))),
    };
    let (mut saved, mut unmarked, mut first_failure) = (0, false, None);
    for &part in parts {
        let Some(file) = files.iter().find(|file| file.part == part) else {
            first_failure.get_or_insert_with(|| format!("A file was not saved. {GONE}"));
            continue;
        };
        let name = safe_file_name(&file.name);
        let done = match content(views, id, part)? {
            Ok(bytes) => save_new(folder, &name, &bytes).map_err(|error| reason(&error).to_owned()),
            Err(why) => Err(why),
        };
        match done {
            Ok(mark) => {
                saved += 1;
                unmarked |= mark == Mark::Missing;
            }
            Err(why) => {
                first_failure.get_or_insert_with(|| format!("{name} was not saved. {why}"));
            }
        }
    }
    let count = match saved {
        1 => "1 file".to_owned(),
        saved => format!("{saved} files"),
    };
    Ok(match first_failure {
        Some(why) => failed(format!("Saved {count} of {}. {why}", parts.len())),
        None if unmarked => Some(Event::Notice(Notice::Done(format!(
            "Saved {count}. This disk cannot mark them as downloads, so your computer will not warn you."
        )))),
        None => Some(Event::Notice(Notice::Done(format!("Saved {count}.")))),
    })
}

/// The files of a message. The error is a sentence.
fn attached(views: &Vault, id: MessageId) -> Result<Result<Vec<Attachment>, String>, SyncError> {
    let Some(raw) = views.raw(id)? else {
        return Ok(Err("The message is not on this computer.".into()));
    };
    let message = views.reader.parse(raw, ParseOptions::default());
    Ok(message
        .map(|message| message.attachments)
        .map_err(|error| error.to_string()))
}

fn open_file(
    views: &Vault,
    id: MessageId,
    part: u32,
    folder: &TakenOut,
) -> Result<Option<Event>, SyncError> {
    let failed = |why: &str| Some(Event::Notice(Notice::Error(why.to_owned())));
    let file = match attached(views, id)? {
        Ok(files) => files.into_iter().find(|one| one.part == part),
        Err(why) => return Ok(failed(&why)),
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
    let Some(raw) = views.raw(id)? else {
        return Ok(Err("The message is not on this computer.".into()));
    };
    let taken = views.reader.attachment(raw, part);
    Ok(taken.map_err(|error| match error {
        crate::sandbox::WorkerError::Parse(_) => GONE.to_owned(),
        error => error.to_string(),
    }))
}
