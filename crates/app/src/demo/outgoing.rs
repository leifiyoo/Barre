use barre_core::mime::Risk;
use barre_core::protocol::{Event, FolderId, MessageId, Notice, Outgoing, Role};

use super::fixtures::{ICLOUD, mail, p};
use super::world::World;

/// Where a draft waits after it was sent, in case the user undoes that.
const REPLACED: FolderId = FolderId(-2);

impl World {
    /// Puts a mail into the sent folder or the drafts.
    pub(super) fn send(&mut self, outgoing: Outgoing, role: Role) {
        let Outgoing {
            draft,
            parts,
            replaces,
        } = outgoing;
        let account = self
            .accounts
            .iter()
            .find(|account| account.address == draft.from.email)
            .map_or(ICLOUD, |account| account.id);
        let body: Vec<_> = draft.text.lines().map(p).collect();
        let mut new = mail(draft.from, &draft.subject, self.now, body).at(account, role);
        new.message.headers.to = draft.to;
        new.message.headers.cc = draft.cc;
        new.message.headers.bcc = draft.bcc;
        for (id, part) in parts {
            let file = self
                .find(id)
                .and_then(|mail| {
                    mail.message
                        .attachments
                        .iter()
                        .find(|file| file.part == part)
                })
                .cloned();
            new = match file {
                Some(file) => new.file(&file.name, &file.mime, file.size, file.risk),
                None => new,
            };
        }
        for file in draft.files {
            new = new.file(
                &file.name,
                &file.mime,
                file.bytes.len() as u64,
                Risk::Normal,
            );
        }
        let id = MessageId(self.mails.iter().map(|(id, _)| id.0).max().unwrap_or(0) + 1);
        self.mails.push((id, new));
        let before = replaces.and_then(|old| Some((old, self.find(old)?.folder)));
        if let Some((old, _)) = before {
            self.change(&[old], |mail| mail.folder = REPLACED);
        }
        if role == Role::Sent {
            self.undo = vec![(id, None)];
            self.undo
                .extend(before.map(|(old, place)| (old, Some(place))));
            self.emit(Event::Notice(Notice::Sent));
            self.emit(Event::Undoable("Sent".into()));
        }
        self.refresh();
    }
}
