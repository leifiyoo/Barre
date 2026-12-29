//! Reads stored mails again, once, after their previews are made differently.

use barre_mime::ParseOptions;

use super::connect::Connect;
use super::report::Report;
use super::run::Core;
use crate::log;
use crate::protocol::MessageId;
use crate::sandbox::WorkerError;
use crate::sync::{SyncError, Vault};

/// The list is shown again after so many mails were read.
const STEP: usize = 50;

impl<C: Connect> Core<C> {
    /// One mail at a time, so that everything else stays quick. What is left when
    /// Barre ends is read at the next start.
    pub fn renew_old_previews(&mut self) {
        let (views, reports) = (self.views.clone(), self.reports.clone());
        self.renewing.spawn(async move {
            let work = async {
                loop {
                    let next = |views: &Vault| Ok(views.store().old_previews(STEP)?);
                    let ids = views.run(next).await?;
                    if ids.is_empty() {
                        return Ok::<_, SyncError>(());
                    }
                    for id in ids {
                        views.run(move |views| renew(views, id)).await?;
                    }
                    // Fails only when the engine is gone.
                    let _ = reports.try_send(Report::Changed);
                }
            };
            if let Err(error) = work.await {
                log::note(&log::describe(&error));
            }
        });
    }
}

fn renew(views: &Vault, id: MessageId) -> Result<(), SyncError> {
    let excerpt = match views.read_body(id, ParseOptions::default())? {
        // Its file is gone. It is fetched again, with a new preview.
        None => return Ok(()),
        Some(Ok(message)) => Some(message.excerpt),
        Some(Err(WorkerError::Start(_))) => return Err(SyncError::Worker),
        Some(Err(_)) => None,
    };
    Ok(views.store().renew_preview(id, excerpt.as_deref())?)
}
