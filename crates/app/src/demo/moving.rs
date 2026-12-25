//! Moves invented mail between folders.

use barre_core::protocol::{AccountId, Event, Folder, FolderChange, FolderId, MessageId, Role};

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

    pub(super) fn empty_trash(&mut self, trash: FolderId) {
        self.mails.retain(|(_, mail)| mail.folder != trash);
        self.undo.clear();
        self.refresh();
    }

    pub(super) fn change_folder(&mut self, account: AccountId, change: FolderChange) {
        let Some(all) = self.tree.get_mut(&account) else {
            return;
        };
        match change {
            FolderChange::Create(name) => {
                // Ids go on where the last one is. `owner` needs them below ten.
                let next = all.iter().map(|folder| folder.id.0 + 1).max();
                if let Some(id) = next.filter(|id| id % 10 != 0) {
                    all.push(Folder {
                        id: FolderId(id),
                        name,
                        role: None,
                        unread: 0,
                    });
                }
            }
            FolderChange::Rename(id, name) => {
                if let Some(folder) = all.iter_mut().find(|folder| folder.id == id) {
                    folder.name = name;
                }
            }
            FolderChange::Delete(id) => {
                all.retain(|folder| folder.id != id);
                self.mails.retain(|(_, mail)| mail.folder != id);
            }
        }
        self.refresh();
    }

    pub(super) fn delete(&mut self, ids: &[MessageId]) {
        self.mails.retain(|(id, mail)| {
            !(ids.contains(id) && mail.folder == folder(owner(mail.folder), Role::Trash))
        });
        self.relocate_to(ids, "Moved to trash", Role::Trash);
    }
}
