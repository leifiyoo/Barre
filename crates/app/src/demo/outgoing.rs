use barre_core::mime::Risk;
use barre_core::protocol::{Event, FolderId, MessageId, Notice, Outgoing, Role, Ticket};

use super::fixtures::{ICLOUD, folder, mail, p};
use super::world::{OUTBOX, World};

/// Where a draft waits after it was sent, in case the user undoes that.
const REPLACED: FolderId = FolderId(-2);

impl World {
    pub(super) fn discard(&mut self, writing: Option<Ticket>, replaces: Option<MessageId>) {
        let saved = self.writing.filter(|(one, _)| Some(*one) == writing);
        if let Some(draft) = saved.map(|(_, id)| id).or(replaces) {
            self.writing = None;
            self.mails.retain(|(id, _)| *id != draft);
            self.refresh();
        }
    }

    /// Puts a mail into the sent folder or the drafts.
    /// Only a mail that is sent has a ticket.
    pub(super) fn send(&mut self, outgoing: Outgoing, ticket: Option<Ticket>) {
        let role = if ticket.is_some() {
            Role::Sent
        } else {
            Role::Drafts
        };
        let Outgoing {
            draft,
            parts,
            renamed,
            replaces,
            writing,
            at,
            remind: _,
        } = outgoing;
        let saved = self.writing.filter(|(one, _)| Some(*one) == writing);
        let replaces = saved.map(|(_, id)| id).or(replaces);
        let account = self
            .accounts
            .iter()
            .find(|account| account.address == draft.from.email)
            .map_or(ICLOUD, |account| account.id);
        let body: Vec<_> = draft.text.lines().map(p).collect();
        let date = at.unwrap_or(self.now);
        let mut new = mail(draft.from, &draft.subject, date, body).at(account, role);
        new.message.headers.to = draft.to;
        new.message.headers.cc = draft.cc;
        new.message.headers.bcc = draft.bcc;
        new.message.headers.in_reply_to = draft.in_reply_to;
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
                Some(mut file) => {
                    if let Some((_, name)) = renamed.iter().find(|(one, _)| *one == (id, part)) {
                        file.name.clone_from(name);
                    }
                    new.file(&file.name, &file.mime, file.size, file.risk)
                }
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
        if at.is_some() {
            new.folder = OUTBOX;
        }
        let id = MessageId(self.mails.iter().map(|(id, _)| id.0).max().unwrap_or(0) + 1);
        self.mails.push((id, new));
        self.planned.extend(at.map(|at| (id, at)));
        if ticket.is_none() {
            self.writing = writing.map(|one| (one, id));
            if let Some(ticket) = writing {
                self.emit(Event::Notice(Notice::Saved(ticket)));
            }
        }
        let before = replaces.and_then(|old| Some((old, self.find(old)?.folder)));
        if let Some((old, _)) = before {
            self.change(&[old], |mail| mail.folder = REPLACED);
        }
        if ticket.is_some() {
            self.undo = vec![(id, None)];
            self.undo_sent = ticket;
            self.undo
                .extend(before.map(|(old, place)| (old, Some(place))));
            self.emit(Event::Notice(Notice::Sent(ticket)));
            let what = if at.is_some() { "Scheduled" } else { "Sent" };
            self.emit(Event::Undoable {
                what: what.into(),
                sent: ticket,
            });
        }
        self.refresh();
    }

    pub(super) fn unschedule(&mut self, id: MessageId) {
        self.planned.retain(|(one, _)| *one != id);
        self.change(&[id], |mail| mail.folder = folder(ICLOUD, Role::Drafts));
        self.emit(Event::Notice(Notice::Unscheduled(id)));
        self.refresh();
    }
}
