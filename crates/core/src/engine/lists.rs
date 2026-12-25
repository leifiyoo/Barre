//! Finds the senders of newsletters.

use async_channel::Sender;
use barre_mime::ParseOptions;

use super::connect::Connect;
use super::run::Core;
use crate::protocol::{AccountId, Event, Notice};
use crate::sync::{SyncError, Vault};

impl<C: Connect> Core<C> {
    /// Answers with what is known, then looks at mail that was stored before
    /// Barre noted this. It takes a while, so it does not hold up commands.
    pub fn show_lists(&mut self) {
        if let Some(before) = self.listing.take() {
            before.abort();
        }
        let (views, events) = (self.views.clone(), self.events.clone());
        self.listing = Some(tokio::spawn(async move {
            read_lists(&views, &events).await;
            let unlisted = views.run(|views| Ok(views.store().unlisted()?));
            let unlisted = match unlisted.await {
                Ok(unlisted) if !unlisted.is_empty() => unlisted,
                Ok(_) => return,
                Err(error) => return report(&events, &error),
            };
            for id in unlisted {
                let look = views.run(move |views| {
                    // One that cannot be read names no way out.
                    let message = views.read_body(id, ParseOptions::default())?;
                    if let Some(message) = message {
                        let way = message.ok().and_then(|one| one.headers.unsubscribe);
                        views.store().set_list(id, way.as_ref())?;
                    }
                    Ok(())
                });
                if let Err(error) = look.await {
                    return report(&events, &error);
                }
            }
            read_lists(&views, &events).await;
        }));
    }
}

pub(super) async fn read_lists(views: &std::sync::Arc<Vault>, events: &Sender<Event>) {
    match views.run(|views| Ok(views.store().mailing_lists()?)).await {
        // Fails only when the window is gone.
        Ok(lists) => drop(events.try_send(Event::Lists(lists))),
        Err(error) => report(events, &error),
    }
}

pub(super) async fn note_left(
    views: &std::sync::Arc<Vault>,
    events: &Sender<Event>,
    list: Option<(AccountId, String)>,
) {
    let Some((account, address)) = list else {
        return;
    };
    let now = std::time::UNIX_EPOCH.elapsed().unwrap_or_default();
    let now = i64::try_from(now.as_secs()).unwrap_or_default();
    let note = views.run(move |views| Ok(views.store().set_left(account, &address, now)?));
    if let Err(error) = note.await {
        report(events, &error);
    }
}

fn report(events: &Sender<Event>, error: &SyncError) {
    let _ = events.try_send(Event::Notice(Notice::Error(error.to_string())));
}
