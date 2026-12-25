//! The list of all attached files.

use barre_mime::ParseOptions;

use super::connect::Connect;
use super::run::Core;
use crate::log;
use crate::protocol::{Event, MessageId};
use crate::sync::{SyncError, Vault};

/// The list is shown again after so many messages were read.
const STEP: usize = 50;

impl<C: Connect> Core<C> {
    pub async fn show_files(&self) {
        match self
            .views
            .run(|views| Ok(views.store().attachments()?))
            .await
        {
            Ok(files) => self.emit(Event::Attachments(files)),
            Err(error) => self.fail(&error),
        }
    }

    /// Reads the stored messages whose files are not listed yet. One at a time,
    /// so that everything else stays quick.
    pub fn list_older_files(&mut self) {
        while self.filing.try_join_next().is_some() {}
        if !self.filing.is_empty() {
            return;
        }
        let (views, events) = (self.views.clone(), self.events.clone());
        self.filing.spawn(async move {
            let work = async {
                let mut before = i64::MAX;
                loop {
                    let next =
                        move |views: &Vault| Ok(views.store().files_unlisted(before, STEP)?);
                    let ids = views.run(next).await?;
                    let Some(last) = ids.last() else {
                        return Ok::<_, SyncError>(());
                    };
                    before = last.0;
                    for id in ids {
                        views.run(move |views| list_one(views, id)).await?;
                    }
                    let files = views.run(|views| Ok(views.store().attachments()?)).await?;
                    // Fails only when the window is gone.
                    let _ = events.try_send(Event::Attachments(files));
                }
            };
            if let Err(error) = work.await {
                log::note(&log::describe(&error));
            }
        });
    }
}

/// A message that cannot be read now is tried again the next time.
fn list_one(views: &Vault, id: MessageId) -> Result<(), SyncError> {
    if let Some(Ok(message)) = views.read_body(id, ParseOptions::default())? {
        views.store().set_attachments(id, &message.attachments)?;
    }
    Ok(())
}
