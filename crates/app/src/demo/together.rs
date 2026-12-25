use barre_core::protocol::{MessageId, Role, Row, View};

use super::fixtures::folder;
use super::view::row;
use super::world::{World, owner};

/// Conversations. The invented mails belong together if their subjects do.
impl World {
    /// One line for each conversation.
    pub(super) fn together(&self, rows: Vec<Row>) -> Vec<Row> {
        if !self.settings.conversations {
            return rows;
        }
        let single = matches!(
            self.view,
            View::AllDrafts | View::Flagged | View::Outbox | View::Attachments | View::Search(_)
        );
        // The long list of the demo has none, and comparing all takes a while.
        if rows.len() > 1000 {
            return rows;
        }
        let mut all: Vec<Row> = Vec::new();
        for mut row in rows {
            let newest = all
                .iter_mut()
                .find(|other| !single && topic(&other.subject) == topic(&row.subject));
            let Some(newest) = newest else {
                row.count = u32::try_from(self.conversation(row.id).len()).unwrap_or(1);
                all.push(row);
                continue;
            };
            newest.others.push(row.id);
            newest.flagged |= row.flagged;
            newest.attachments |= row.attachments;
            if row.unread {
                newest.unread = true;
                newest.opens = row.id;
            }
        }
        all
    }

    /// Mutes all mail that belongs to the conversations of `ids`.
    pub(super) fn mute(&mut self, ids: &[MessageId], on: bool) {
        let meant = ids.iter().filter_map(|id| self.find(*id));
        let topics: Vec<_> = meant
            .map(|mail| topic(&mail.message.headers.subject).to_owned())
            .collect();
        for (_, mail) in &mut self.mails {
            if topics
                .iter()
                .any(|one| one == topic(&mail.message.headers.subject))
            {
                mail.muted = on;
            }
        }
    }

    pub(super) fn conversation(&self, id: MessageId) -> Vec<Row> {
        let Some(open) = self.find(id).filter(|_| self.settings.conversations) else {
            return Vec::new();
        };
        let gone = |place| {
            let account = owner(place);
            [Role::Trash, Role::Spam]
                .map(|role| folder(account, role))
                .contains(&place)
        };
        let subject = topic(&open.message.headers.subject);
        let mut rows: Vec<_> = self
            .mails
            .iter()
            .filter(|(other, mail)| {
                *other == id
                    || (!gone(mail.folder) && topic(&mail.message.headers.subject) == subject)
            })
            .map(|(id, mail)| Row {
                draft: mail.folder == folder(owner(mail.folder), Role::Drafts),
                ..row(*id, mail)
            })
            .collect();
        rows.sort_by_key(|row| (row.date, row.id));
        rows
    }
}

fn topic(subject: &str) -> &str {
    subject.trim_start_matches("Re: ")
}
