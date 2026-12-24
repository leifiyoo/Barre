//! Pictures that lie on a server of the sender. Getting one tells them that the
//! mail was opened, so it takes a click or a sender that the user trusts.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use barre_mime::{Block, ImageRef, Message, Verdict};
use barre_net::{LARGEST_PICTURE, StrangerError};
use tokio::sync::OwnedSemaphorePermit;
use tokio::task::JoinSet;

use super::connect::Connect;
use super::open::{MOST_PICTURES, Opening, visit};
use super::pages::Canvas;
use super::run::Core;
use crate::protocol::{Event, MessageId, Notice, RemoteImages, Settings};
use crate::store::MessageFacts;

/// Pictures that are fetched at the same time, for all messages together.
pub(super) const MOST_FETCHED: usize = 4;
/// For all pictures of one message.
const LARGEST_SUM: u64 = 50 * 1024 * 1024;

impl<C: Connect> Core<C> {
    /// Lets the task that opened the message go on.
    pub fn load_images(&self, id: MessageId) {
        if self.open == Some(id) && self.settings.remote_images != RemoteImages::Never {
            self.wanted.send_replace(true);
        }
    }
}

/// Whether the pictures come without a click. `checked` means that the provider
/// of the account checks senders and Barre can read the result.
pub(super) fn load_at_once(
    settings: &Settings,
    message: &Message,
    facts: &MessageFacts,
    trusted: bool,
    checked: bool,
) -> bool {
    let auth = message.headers.auth;
    let honest = !auth.failed() && !facts.spam;
    // Anybody can write the address of a trusted sender into a mail. Where the
    // provider says what it found, it has to have found that the sender is real.
    let trusted = trusted && (!checked || auth.dmarc == Verdict::Pass);
    honest
        && match settings.remote_images {
            RemoteImages::Always => true,
            RemoteImages::Ask => trusted,
            RemoteImages::Never => false,
        }
}

pub(super) fn far_pictures(message: &Message) -> Vec<String> {
    let mut urls = Vec::new();
    visit(&message.body, &mut |block| {
        if let Block::Image(ImageRef::Remote { url, .. }) = block
            && !urls.contains(url)
            && urls.len() < MOST_PICTURES
        {
            urls.push(url.clone());
        }
    });
    urls
}

impl<C: Connect> Opening<C> {
    /// Ends with the task that opened the message, so when another one opens.
    pub(super) async fn show_far_pictures(
        self: &Arc<Self>,
        urls: Vec<String>,
        page: Option<&Arc<Canvas>>,
    ) {
        if urls.is_empty() {
            return;
        }
        // Fails only if nobody can ask any more, and `self` holds a sender.
        if self
            .wanted
            .subscribe()
            .wait_for(|wanted| *wanted)
            .await
            .is_err()
        {
            return;
        }
        let left = Arc::new(AtomicU64::new(LARGEST_SUM));
        let mut all = JoinSet::new();
        for url in urls {
            // Both are taken here, so that the first pictures of the mail come first.
            // Later ones could use up the sum before them.
            let Ok(turn) = self.fetchers.clone().acquire_owned().await else {
                break;
            };
            // The largest one is taken off before, because others load meanwhile.
            let less = |left: u64| left.checked_sub(LARGEST_PICTURE);
            let taken = left.try_update(Ordering::Relaxed, Ordering::Relaxed, less);
            if taken.is_err() {
                continue;
            }
            let (this, left, page) = (self.clone(), left.clone(), page.cloned());
            all.spawn(async move { this.show_far_picture(url, turn, &left, page).await });
        }
        let mut shown = false;
        while let Some(one) = all.join_next().await {
            shown |= one.unwrap_or(false);
        }
        if !shown {
            let why = "The images could not be loaded.";
            self.emit(Event::Notice(Notice::Error(why.into())));
        }
    }

    /// False if it stays an empty frame.
    /// `left` is already without the largest size, and gets back what was not used.
    async fn show_far_picture(
        &self,
        url: String,
        fetching: OwnedSemaphorePermit,
        left: &AtomicU64,
        page: Option<Arc<Canvas>>,
    ) -> bool {
        let bytes = {
            let _fetching = fetching;
            let picture = self.connect.picture(url.clone()).await;
            let used = match &picture {
                Ok(bytes) => bytes.len() as u64,
                // Nobody knows how much of it came.
                Err(StrangerError::TooLarge | StrangerError::Broken) => LARGEST_PICTURE,
                Err(_) => 0,
            };
            left.fetch_add(LARGEST_PICTURE.saturating_sub(used), Ordering::Relaxed);
            let Ok(bytes) = picture else {
                return false;
            };
            bytes
        };
        let Ok(turn) = self.turn().await else {
            return false;
        };
        let picture = self.views.run(move |views| {
            let _turn = turn;
            let picture = views.reader.image(bytes.clone());
            Ok(picture.ok().map(|picture| (picture, bytes)))
        });
        let Ok(Some((picture, bytes))) = picture.await else {
            return false;
        };
        if let Some(page) = page {
            page.add(url.clone(), bytes);
        }
        let fits = self.room.take(&picture);
        if fits {
            self.emit(Event::Image(self.id, url, Arc::new(picture)));
        }
        fits
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::AccountId;

    #[test]
    fn trust_does_not_count_for_a_mail_that_somebody_else_wrote() {
        let settings = |remote_images| Settings {
            remote_images,
            ..Settings::default()
        };
        let [ask, always, never] =
            [RemoteImages::Ask, RemoteImages::Always, RemoteImages::Never].map(settings);
        let mut message = Message::default();
        let mut facts = MessageFacts {
            account: AccountId(1),
            from_name: String::new(),
            from_address: "mia@example.com".into(),
            draft: false,
            spam: false,
        };
        assert!(load_at_once(&ask, &message, &facts, true, false));
        assert!(!load_at_once(&ask, &message, &facts, false, false));
        assert!(load_at_once(&always, &message, &facts, false, false));
        assert!(!load_at_once(&never, &message, &facts, true, false));
        assert!(!load_at_once(&ask, &message, &facts, true, true));
        message.headers.auth.dkim = Verdict::Pass;
        // It may be the signature of another domain.
        assert!(!load_at_once(&ask, &message, &facts, true, true));
        message.headers.auth.dmarc = Verdict::Pass;
        assert!(load_at_once(&ask, &message, &facts, true, true));
        facts.spam = true;
        assert!(!load_at_once(&always, &message, &facts, true, false));
        facts.spam = false;
        message.headers.auth.dmarc = Verdict::Fail;
        assert!(!load_at_once(&ask, &message, &facts, true, false));
        assert!(!load_at_once(&always, &message, &facts, true, false));
    }
}
