//! What an account tells the engine about what a sync changed.

use super::account::Runner;
use super::connect::Connect;
use super::report::Report;
use crate::log;
use crate::protocol::MessageId;
use crate::sync::{Changes, Mailbox, SyncError};

/// A connection that works. When it ends, for whatever reason, the user still
/// hears what it found.
pub struct Open<'a, C: Connect> {
    pub runner: &'a Runner<C>,
    pub mailbox: Mailbox<C::Session>,
    pub announce: bool,
    /// New mail that is being read before it is announced.
    pub untold: Vec<MessageId>,
}

impl<C: Connect> Open<'_, C> {
    /// Says what a step changed. New mail is announced once it is read, or when
    /// reading it fails.
    pub async fn hand_over(&mut self, mut changes: Changes) -> Result<(), SyncError> {
        if self.announce {
            self.untold.append(&mut changes.new);
        }
        self.tell(&changes);
        let read = self.mailbox.read_ahead(&self.untold).await;
        self.tell_new();
        read
    }

    fn tell_new(&mut self) {
        let new = std::mem::take(&mut self.untold);
        if !new.is_empty() {
            let (id, count) = (self.runner.id.0, new.len());
            log::note(&format!("account {id}: {count} new in the inbox"));
            self.runner.report(Report::New(new));
            // What the text of the mail changed in the list.
            self.runner.report(Report::Changed);
        }
    }

    fn tell(&self, changes: &Changes) {
        for reason in &changes.refused {
            self.runner.report(Report::Refused(reason.clone()));
        }
        self.runner.report(Report::Changed);
    }
}

impl<C: Connect> Drop for Open<'_, C> {
    fn drop(&mut self) {
        let mut rest = self.mailbox.take_found();
        if self.announce {
            self.untold.append(&mut rest.new);
        }
        self.tell_new();
        if rest != Changes::default() {
            self.tell(&rest);
        }
    }
}
