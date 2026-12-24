//! Opens a mail from a file, such as one that was saved from another program.

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use barre_mime::{LARGEST_MAIL, ParseOptions};

use super::connect::Connect;
use super::open::{Opening, pictures_in};
use super::pictures::far_pictures;
use crate::protocol::{Event, Opened};
use crate::sync::SyncError;

impl<C: Connect> Opening<C> {
    /// Like `open`, but nothing in the file is believed: not who sent it, and
    /// not what a server wrote about that. So its pictures wait for a click.
    pub(super) async fn open_file(
        &self,
        path: PathBuf,
    ) -> Result<Result<Vec<String>, String>, SyncError> {
        let options = ParseOptions {
            strip_tracking: self.settings.strip_tracking,
            ..ParseOptions::default()
        };
        let (id, turn) = (self.id, self.turn().await?);
        let read = self.views.run(move |views| {
            let _turn = turn;
            let Some(account) = views.store().accounts()?.into_iter().next() else {
                return Ok(Err("Add an account first.".into()));
            };
            let raw = match read(&path) {
                Ok(raw) => raw,
                Err(sentence) => return Ok(Err(sentence.to_owned())),
            };
            let message = views.reader.parse(raw.clone(), options);
            if message.is_ok() {
                views.keep_outside(id, raw);
            }
            let message = message.map_err(|error| error.to_string());
            Ok(message.map(|message| (account.id, message)))
        });
        let (account, message) = match read.await? {
            Ok(read) => read,
            Err(sentence) => return Ok(Err(sentence)),
        };
        let (pictures, far) = (pictures_in(&message), far_pictures(&message));
        self.emit(Event::Opened(
            id,
            Box::new(Opened {
                account,
                message,
                draft: false,
                known_sender: false,
                images_allowed: false,
            }),
        ));
        self.show_pictures(pictures).await?;
        Ok(Ok(far))
    }
}

/// The error is a sentence.
fn read(path: &Path) -> Result<Vec<u8>, &'static str> {
    const UNREADABLE: &str = "This file could not be read.";
    let file = File::open(path).map_err(|_| UNREADABLE)?;
    // Devices have names like files, and reading from one may never end.
    if !file.metadata().is_ok_and(|about| about.is_file()) {
        return Err(UNREADABLE);
    }
    let most = LARGEST_MAIL as u64;
    let mut raw = Vec::new();
    let mut file = file.take(most + 1);
    file.read_to_end(&mut raw).map_err(|_| UNREADABLE)?;
    match raw.len() as u64 > most {
        true => Err("This file is too large for a mail."),
        false => Ok(raw),
    }
}
