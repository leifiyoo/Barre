//! Moves invented mail between folders.

use barre_core::protocol::{Event, FolderId, MessageId, Role};

use super::fixtures::{Mail, folder};
use super::world::{World, owner};

impl World {
    pub(super) fn relocate_to(&mut self, ids: &[MessageId], done: &str, role: Role) {
        self.relocate(ids, done, |mail| folder(owner(mail.folder), role));
    }

    pub(super) fn relocate(
        &mut self,
        ids: &[MessageId],
        done: &str,
        to: impl Fn(&Mail) -> FolderId,
    ) {
        let mut moved = Vec::new();
        for (id, mail) in &mut self.mails {
            if ids.contains(id) {
                moved.push((*id, Some(mail.folder)));
                mail.folder = to(mail);
            }
        }
        if !moved.is_empty() {
            self.undo = moved;
            self.undo_sent = None;
            self.emit(Event::Undoable {
                what: done.into(),
                sent: None,
            });
        }
        self.refresh();
    }

    pub(super) fn delete(&mut self, ids: &[MessageId]) {
        self.mails.retain(|(id, mail)| {
            !(ids.contains(id) && mail.folder == folder(owner(mail.folder), Role::Trash))
        });
        self.relocate_to(ids, "Deleted", Role::Trash);
    }
}
