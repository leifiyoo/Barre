use barre_net::{MailSession, NetError, SearchFor};
use tokio::sync::oneshot;
use tokio::time::Instant;

use super::{Mailbox, SyncError};
use crate::protocol::MessageId;

/// Something the user waits for. If the connection is lost, the sender of the
/// answer is dropped, and whoever waits hears about it.
#[derive(Debug)]
pub enum Job {
    /// Fetch a message that is not on this computer.
    Fetch(MessageId, oneshot::Sender<()>),
    /// Look for mail whose text is not on this computer.
    Search(SearchFor, oneshot::Sender<Vec<MessageId>>),
    /// Look for changes in all folders now.
    SyncNow,
    /// The user changed something, and the server should know.
    Push,
}

impl<S: MailSession> Mailbox<S> {
    /// Does what is waiting, between two steps of a longer sync.
    pub(super) async fn serve_jobs(&mut self) -> Result<(), SyncError> {
        while let Ok(job) = self.jobs.try_recv() {
            self.serve(job).await?;
        }
        Ok(())
    }

    /// Does one job. True if all folders should be compared.
    pub async fn serve(&mut self, job: Job) -> Result<bool, SyncError> {
        match job {
            Job::SyncNow => Ok(true),
            Job::Push => {
                self.push_at = Some(Instant::now());
                Ok(false)
            }
            // The user looks for something else meanwhile.
            Job::Search(_, done) if done.is_closed() => Ok(false),
            Job::Search(wanted, done) => {
                let found = self.search(&wanted).await?;
                // Fails if nobody waits any more.
                let _ = done.send(found);
                Ok(false)
            }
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
