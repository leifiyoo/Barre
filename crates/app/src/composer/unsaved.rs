//! Mails whose composer is closed and that the drafts do not have yet.

use barre_core::protocol::Ticket;
use barre_i18n::tf;

use super::Start;

pub(super) fn not_saved(reason: &str) -> String {
    tf("The draft was not saved. {reason}", &[("reason", reason)])
}

struct Waiting {
    start: Start,
    /// How many saves were not answered yet. Only the last one counts.
    asked: u32,
}

/// Keeps a mail until the engine says that it is saved. Without this, a full
/// disk would cost the user what they wrote.
#[derive(Default)]
pub struct Unsaved {
    waiting: Vec<Waiting>,
    /// Not saved. They are opened again, with the reason.
    refused: Vec<(Start, String)>,
}

impl Unsaved {
    #[cfg(test)]
    pub fn holds_any(&self) -> bool {
        !self.waiting.is_empty() || !self.refused.is_empty()
    }

    pub fn wait(&mut self, asked: u32, start: Start) {
        self.waiting.push(Waiting { start, asked });
    }

    /// The engine answered a save. Returns a sentence if the user closed the
    /// mail although it could not be saved before either.
    pub fn answered(&mut self, ticket: Ticket, reason: Option<&str>) -> Option<String> {
        let mut all = self.waiting.iter();
        let place = all.position(|one| one.start.mail.writing == Some(ticket))?;
        let one = self.waiting.get_mut(place)?;
        one.asked = one.asked.saturating_sub(1);
        if one.asked > 0 {
            return None;
        }
        let mut start = self.waiting.remove(place).start;
        let reason = reason?;
        if start.refused {
            return Some(not_saved(reason));
        }
        start.unsaved = true;
        start.refused = true;
        self.refused.push((start, reason.to_owned()));
        None
    }

    /// The next one to open again.
    pub fn next(&mut self) -> Option<(Start, String)> {
        self.refused.pop()
    }
}
