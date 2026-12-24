//! The connection of an account that waits for new mail.

use std::time::Duration;

use barre_net::{IdleEvent, MailSession, NetError};
use tokio::sync::Notify;
use tokio::time::{Instant, sleep};

use super::account::{Runner, STABLE};
use super::connect::Connect;
use crate::log;
use crate::protocol::Role;
use crate::store::FolderPlace;
use crate::sync::SyncError;

/// Servers may end a connection that was idle for 30 minutes.
const RENEW: Duration = Duration::from_secs(25 * 60);

/// How often to look for new mail if the server allows only one connection.
const ASK: Duration = Duration::from_secs(60);

impl<C: Connect> Runner<C> {
    /// The waiting connection. Some servers allow only one, or end this one now
    /// and then. That never ends the working connection: it looks for new mail
    /// every minute until waiting works again.
    pub(super) async fn listen(&self, arrived: &Notify) -> Result<(), SyncError> {
        const MOST_ROUNDS: u32 = 15;
        let id = self.id;
        let places = self
            .vault
            .run(move |vault| Ok(vault.store().places(id)?))
            .await?;
        let is_inbox = |place: &FolderPlace| place.role == Some(Role::Inbox);
        let Some(inbox) = places.into_iter().find(is_inbox) else {
            return Ok(());
        };
        let mut rounds = 0;
        loop {
            let start = Instant::now();
            let error = self.wait_at(&inbox.path, arrived).await;
            log::note(&format!(
                "account {}, waiting: {}",
                id.0,
                log::describe(&error.clone().into())
            ));
            if matches!(error, NetError::CertificateChanged { .. }) {
                return Err(error.into());
            }
            // If the network is gone, the working connection finds out now.
            arrived.notify_one();
            if start.elapsed() > STABLE {
                rounds = 0;
            }
            for _ in 0..rounds {
                sleep(ASK).await;
                arrived.notify_one();
            }
            rounds = (rounds * 2 + 1).min(MOST_ROUNDS);
        }
    }

    /// Waits until the connection ends. The server speaks up when the inbox
    /// changes.
    async fn wait_at(&self, inbox: &str, arrived: &Notify) -> NetError {
        let waiting = async {
            let session = self.connect.imap(self.server.clone(), self.login.clone());
            let mut session = session.await?;
            session.select(inbox).await?;
            // Something could have arrived before this connection listened.
            arrived.notify_one();
            loop {
                if session.idle(RENEW).await? == IdleEvent::Changed {
                    arrived.notify_one();
                }
            }
        };
        let ended: Result<std::convert::Infallible, NetError> = waiting.await;
        match ended {
            Err(error) => error,
        }
    }
}
