use std::pin::Pin;

use barre_net::{MailSession, NetError, SearchFor};
use tokio::sync::oneshot;
use tokio::time::Instant;

use super::{Mailbox, Progress, SyncError};
use crate::protocol::{FolderChange, MessageId};

/// Something the user waits for. If the connection is lost, the sender of the
/// answer is dropped, and whoever waits hears about it.
#[derive(Debug)]
pub enum Job {
    /// Fetch a message that is not on this computer.
    Fetch(MessageId, oneshot::Sender<()>),
    /// Look for mail whose text is not on this computer. `None` if the server
    /// refuses to.
    Search(SearchFor, oneshot::Sender<Option<Vec<MessageId>>>),
    /// Create, rename or delete a folder.
    Folder(FolderChange),
    /// Look for changes in all folders now.
    SyncNow,
    /// The same for the user. Answered after the inbox, which is what they wait for.
    Refresh(oneshot::Sender<()>),
    /// The user changed something, and the server should know.
    Push,
}

impl<S: MailSession> Mailbox<S> {
    /// Does what is waiting, between two steps of something longer. True if all
    /// folders should be compared.
    pub(super) fn serve_jobs<'a>(
        &'a mut self,
        progress: Progress<'a>,
    ) -> Pin<Box<dyn Future<Output = Result<bool, SyncError>> + Send + 'a>> {
        // Boxed, because a search serves others and can be served itself.
        Box::pin(async {
            let mut compare = false;
            while let Ok(job) = self.jobs.try_recv() {
                compare |= self.serve(job, progress).await?;
            }
            Ok(compare)
        })
    }

    /// Does one job. True if all folders should be compared.
    pub async fn serve(&mut self, job: Job, progress: Progress<'_>) -> Result<bool, SyncError> {
        match job {
            Job::SyncNow => Ok(true),
            Job::Folder(change) => match self.change_folder(change).await {
                // Shown at once. The folders are already taken over, and whoever
                // waits should not wait for the mail in all the others.
                Ok(()) => {
                    progress();
                    Ok(false)
                }
                Err(SyncError::Net(error @ NetError::Refused(_))) => {
                    self.found.refused.push(error.to_string());
                    Ok(true)
                }
                Err(error) => Err(error),
            },
            Job::Refresh(done) => {
                self.waiting.push(done);
                Ok(true)
            }
            Job::Push => {
                self.push_at = Some(Instant::now());
                Ok(false)
            }
            // The user looks for something else meanwhile.
            Job::Search(_, done) if done.is_closed() => Ok(false),
            Job::Search(wanted, done) => self.search(&wanted, done, progress).await,
            // Another message was opened meanwhile.
            Job::Fetch(_, done) if done.is_closed() => Ok(false),
            Job::Fetch(id, done) => {
                let place = self
                    .vault
                    .run(move |vault| Ok(vault.store().location(id)?))
                    .await?;
                if let Some(place) = place {
                    match self.fetch_body(&place).await {
                        // It moved. The one who waits gets no message, and the
                        // next sync finds it.
                        Err(SyncError::Net(NetError::Gone)) => {}
                        fetched => fetched?,
                    }
                }
                // Fails if nobody waits any more.
                let _ = done.send(());
                Ok(false)
            }
        }
    }
}
