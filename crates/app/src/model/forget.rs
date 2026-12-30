//! What stays when Barre is locked or starts over.

use super::Model;

impl Model {
    /// Forgets everything, also what a lock keeps.
    pub(super) fn start_over(&mut self) {
        self.close();
        *self = Self {
            unused: std::mem::take(&mut self.unused),
            // A late answer must not match a new mail.
            tickets: self.tickets,
            // A build capability, not a choice stored with the mail.
            statistics: self.statistics,
            update: std::mem::take(&mut self.update),
            ..Self::new(self.engine.clone(), self.real)
        };
    }

    /// Drops everything that came out of a mail.
    pub(super) fn lock(&mut self) {
        self.close();
        let engine = self.engine.clone();
        let unused = std::mem::take(&mut self.unused);
        let settings = std::mem::take(&mut self.settings);
        *self = Self {
            settings,
            unused,
            locked: true,
            // A late answer must not match a new mail.
            tickets: self.tickets,
            // Reported only when it changes. No mail in it.
            offline: self.offline,
            failures: std::mem::take(&mut self.failures),
            scheduled: std::mem::take(&mut self.scheduled),
            // Nobody else has these. They are not shown until it is unlocked.
            unsaved: std::mem::take(&mut self.unsaved),
            // A build capability, not a choice stored with the mail.
            statistics: self.statistics,
            update: std::mem::take(&mut self.update),
            ..Self::new(engine, self.real)
        };
    }
}
