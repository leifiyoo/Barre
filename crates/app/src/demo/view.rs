use std::sync::Arc;

use barre_core::faces::site_of;
use barre_core::mime::{Address, Bitmap, Block, ImageRef, Message};
use barre_core::protocol::{
    AccountId, AttachmentRow, Event, Folder, MessageId, Opened, Role, Row, View,
};

use super::designs;
use super::fixtures::{Mail, folder, plain_text};
use super::painter::Job;
use super::world::{OUTBOX, World, owner};

/// What the demo shows, without changing anything.
impl World {
    pub(super) fn folders(&self, account: AccountId) -> Vec<Folder> {
        let mut all = self.tree.get(&account).cloned().unwrap_or_default();
        for (_, mail) in self.mails.iter().filter(|(_, mail)| mail.unread) {
            if let Some(folder) = all.iter_mut().find(|folder| folder.id == mail.folder) {
                folder.unread += 1;
            }
        }
        all
    }

    pub(super) fn rows(&self) -> Vec<Row> {
        let mut rows: Vec<_> = self
            .mails
            .iter()
            .filter(|(id, mail)| self.is_in_view(*id, mail))
            .map(|(id, mail)| Row {
                wakes: self.wakes(*id),
                ..row(*id, mail)
            })
            .collect();
        rows.sort_by_key(|row| (-row.date, row.id));
        let mut rows = self.together(rows);
        // Flagged mail is pinned to the top of inboxes and folders.
        if matches!(self.view, View::AllInboxes | View::Folder(_)) {
            rows.sort_by_key(|row| !row.flagged);
        }
        rows
    }

    /// What the list shows now.
    pub(super) fn list(&self) -> Event {
        if self.view == View::Attachments {
            return Event::Attachments(self.attachments());
        }
        Event::Rows(self.view.clone(), self.rows())
    }

    fn attachments(&self) -> Vec<AttachmentRow> {
        let gone = |mail: &Mail| {
            let account = owner(mail.folder);
            [Role::Trash, Role::Spam]
                .iter()
                .any(|role| folder(account, *role) == mail.folder)
        };
        let mut all: Vec<_> = self
            .mails
            .iter()
            .filter(|(_, mail)| !gone(mail))
            .flat_map(|(id, mail)| {
                let line = row(*id, mail);
                mail.message
                    .attachments
                    .iter()
                    .map(move |file| AttachmentRow {
                        message: *id,
                        part: file.part,
                        name: file.name.clone(),
                        mime: file.mime.clone(),
                        size: file.size,
                        from: line.from.clone(),
                        address: line.address.clone(),
                        subject: line.subject.clone(),
                        date: line.date,
                    })
            })
            .collect();
        all.sort_by_key(|file| (-file.date, file.message, file.part));
        all
    }

    pub(super) fn suggest(&self, words: String) {
        let start = words.trim().to_lowercase();
        let mut people: Vec<Address> = Vec::new();
        for (_, mail) in &self.mails {
            for person in &mail.message.headers.from {
                let name = person.label().to_lowercase();
                let fits = person.email.starts_with(&start)
                    || name.split_whitespace().any(|part| part.starts_with(&start));
                let known = people.iter().any(|known| known.email == person.email);
                if fits && !known && people.len() < 5 {
                    people.push(person.clone());
                }
            }
        }
        self.emit(Event::Suggested(words, people));
    }

    /// The newest messages with these words, whatever the list shows.
    pub(super) fn find_words(&self, words: &str) -> Vec<Row> {
        let mut rows: Vec<_> = self
            .mails
            .iter()
            .filter(|(_, mail)| has_words(mail, words))
            .map(|(id, mail)| row(*id, mail))
            .collect();
        rows.sort_by_key(|row| (-row.date, row.id));
        rows.truncate(20);
        rows
    }

    fn wakes(&self, id: MessageId) -> Option<i64> {
        let found = self.snoozed.iter().find(|(other, _)| *other == id);
        found.map(|(_, until)| *until)
    }

    fn is_in_view(&self, id: MessageId, mail: &Mail) -> bool {
        let has_role = |role| {
            self.accounts
                .iter()
                .any(|account| folder(account.id, role) == mail.folder)
        };
        match &self.view {
            View::AllInboxes => has_role(Role::Inbox) && self.wakes(id).is_none(),
            View::Snoozed => self.wakes(id).is_some(),
            View::Flagged => mail.flagged,
            View::AllDrafts => has_role(Role::Drafts),
            View::AllSent => has_role(Role::Sent),
            View::AllArchived => has_role(Role::Archive),
            View::AllTrash => has_role(Role::Trash),
            View::Outbox => mail.folder == OUTBOX,
            View::Attachments => false,
            View::Folder(folder) => mail.folder == *folder,
            View::Search(words) => has_words(mail, words),
        }
    }

    pub(super) fn find(&self, id: MessageId) -> Option<&Mail> {
        self.mails
            .iter()
            .find(|(other, _)| *other == id)
            .map(|(_, mail)| mail)
    }

    pub(super) fn find_draft(&mut self, to: MessageId) {
        let name = self
            .find(to)
            .and_then(|mail| mail.message.headers.message_id.clone());
        let drafts = |place| folder(owner(place), Role::Drafts) == place;
        let found = name.and_then(|name| {
            let mut all = self.mails.iter().rev();
            all.find(|(_, mail)| {
                drafts(mail.folder) && mail.message.headers.in_reply_to.as_ref() == Some(&name)
            })
        });
        let found = found.map(|(id, mail)| {
            let opened = Opened {
                account: owner(mail.folder),
                designed: false,
                message: mail.message.clone(),
                draft: true,
                known_sender: false,
                images_allowed: false,
            };
            Box::new((*id, opened))
        });
        self.emit(Event::DraftFound(to, found));
    }

    pub(super) fn open(&mut self, id: MessageId) {
        let Some(mail) = self.find(id) else { return };
        let trusted = self
            .settings
            .trusted_senders
            .contains(&sender(&mail.message).1);
        let opened = Opened {
            account: owner(mail.folder),
            designed: self.painter.is_some() && mail.message.page.is_some(),
            message: mail.message.clone(),
            draft: folder(owner(mail.folder), Role::Drafts) == mail.folder,
            known_sender: mail.known_sender,
            images_allowed: trusted,
        };
        self.emit(Event::Conversation(id, self.conversation(id)));
        self.emit(Event::Opened(id, Box::new(opened)));
        self.images = trusted;
        self.send_images(id, trusted);
        self.send_previews(id);
        self.paint();
    }

    /// Draws the open message if it has a design.
    pub(super) fn paint(&self) {
        let mail = self.open.and_then(|id| Some((id, self.find(id)?)));
        let page = mail.and_then(|(id, mail)| Some((id, mail.message.page.clone()?)));
        if let (Some(painter), Some((id, html))) = (&self.painter, page) {
            painter.paint(Job {
                id,
                html,
                pictures: designs::pictures().filter(|_| self.images).collect(),
                size: self.page_size,
            });
        }
    }

    /// Pictures inside the mail always, those on a server only if `remote`.
    pub(super) fn send_images(&self, id: MessageId, remote: bool) {
        let Some(mail) = self.find(id) else { return };
        for block in &mail.message.body {
            let key = match block {
                Block::Image(ImageRef::Remote { url, .. }) if remote => url.clone(),
                Block::Image(ImageRef::Inline { part }) => format!("part:{part}"),
                _ => continue,
            };
            let picture = designs::picture(&key).unwrap_or_else(picture);
            self.emit(Event::Image(id, key, Arc::new(picture)));
        }
    }
}

/// Name and address of the sender.
pub(super) fn sender(message: &Message) -> (String, String) {
    message
        .headers
        .from
        .first()
        .map_or_else(Default::default, |from| {
            (from.label().into(), from.email.clone())
        })
}

pub(super) fn row(id: MessageId, mail: &Mail) -> Row {
    let headers = &mail.message.headers;
    let (from, address) = sender(&mail.message);
    let proven = site_of(&address).is_some_and(|site| designs::sign(&site).is_some());
    let words = plain_text(&mail.message.body);
    let words: Vec<_> = words.split_whitespace().take(40).collect();
    Row {
        id,
        account: owner(mail.folder),
        from,
        address,
        subject: headers.subject.clone(),
        preview: words.join(" "),
        date: headers.date.unwrap_or(0),
        unread: mail.unread,
        flagged: mail.flagged,
        attachments: !mail.message.attachments.is_empty(),
        proven,
        muted: mail.muted,
        count: 1,
        others: Vec::new(),
        opens: id,
        wakes: None,
        unanswered: false,
        draft: false,
        summarized: false,
    }
}

/// A calm landscape: sky above, field below.
fn picture() -> Bitmap {
    let (width, height) = (640_u32, 280_u32);
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            let hill = 170 + ((x as f32 / 90.0).sin() * 18.0) as u32;
            let shade = (y / 4) as u8;
            let color = if y < hill {
                [196 - shade, 214 - shade / 2, 226]
            } else {
                [92, 128 - shade / 2, 96]
            };
            rgba.extend(color);
            rgba.push(255);
        }
    }
    Bitmap {
        width,
        height,
        rgba,
    }
}

fn has_words(mail: &Mail, words: &str) -> bool {
    let (name, address) = sender(&mail.message);
    let subject = &mail.message.headers.subject;
    if let Some(from) = words.strip_prefix("from:") {
        return address.eq_ignore_ascii_case(from.trim_matches('"'));
    }
    let words = words.to_lowercase();
    [&name, &address, subject, &mail.message.text]
        .iter()
        .any(|text| text.to_lowercase().contains(&words))
}
