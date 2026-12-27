//! Finds the draft that already answers a mail, so that "Reply" goes on with it
//! and does not start a second one.

use barre_mime::ParseOptions;

use super::connect::Connect;
use super::run::Core;
use crate::protocol::{Event, MessageId, Opened};
use crate::store::{People, StoreError};
use crate::sync::{SyncError, Vault};

impl<C: Connect> Core<C> {
    pub(super) async fn find_draft(&mut self, to: MessageId) {
        let strip_tracking = self.settings.strip_tracking;
        let found = self.views.run(move |views| {
            let options = ParseOptions {
                strip_tracking,
                ..ParseOptions::default()
            };
            answer_of(views, to, &options)
        });
        let found = found.await.unwrap_or_else(|error| {
            // Without the draft the user gets a new answer, which is no harm.
            crate::log::note(&crate::log::describe(&error));
            None
        });
        self.emit(Event::DraftFound(to, found.map(Box::new)));
    }
}

/// The newest draft in the conversation that answers `to`.
fn answer_of(
    views: &Vault,
    to: MessageId,
    options: &ParseOptions,
) -> Result<Option<(MessageId, Opened)>, SyncError> {
    let (name, rows) = {
        let store = views.store();
        (store.message_id(to)?, store.conversation(to)?)
    };
    let Some(name) = name else {
        return Ok(None);
    };
    for row in rows.iter().rev().filter(|row| row.draft && row.id != to) {
        // One that is not here, or cannot be read, cannot be gone on with.
        let Some(Ok(mut message)) = views.read_body(row.id, options.clone())? else {
            continue;
        };
        if message.headers.in_reply_to.as_deref() != Some(name.as_str()) {
            continue;
        }
        // The mail itself has no blind copies.
        let people: Result<Option<People>, StoreError> = views.store().people(row.id);
        if let Some(People { to, cc, bcc }) = people? {
            let headers = &mut message.headers;
            (headers.to, headers.cc, headers.bcc) = (to, cc, bcc);
        }
        let opened = Opened {
            account: row.account,
            message,
            designed: false,
            draft: true,
            known_sender: false,
            images_allowed: false,
        };
        return Ok(Some((row.id, opened)));
    }
    Ok(None)
}
