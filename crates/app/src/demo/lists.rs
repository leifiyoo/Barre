//! The newsletters of the demo.

use barre_core::protocol::{Event, MailingList, MessageId};

use super::view::sender;
use super::world::World;

impl World {
    fn lists(&self) -> Vec<MailingList> {
        let mut lists: Vec<MailingList> = Vec::new();
        for (id, mail) in &self.mails {
            let Some(way) = mail.message.headers.unsubscribe.clone() else {
                continue;
            };
            let (name, address) = sender(&mail.message);
            if lists.iter().any(|one| one.address == address) {
                continue;
            }
            let mails = self.mails.iter();
            let mails = mails.filter(|(_, one)| sender(&one.message).1 == address);
            lists.push(MailingList {
                id: *id,
                account: super::fixtures::ICLOUD,
                left: self.left.contains(&address),
                ignored: false,
                mails: u32::try_from(mails.count()).unwrap_or(u32::MAX),
                latest: mail.message.headers.date.unwrap_or(self.now),
                name,
                address,
                way,
            });
        }
        lists
    }

    pub(super) fn show_lists(&self) {
        self.emit(Event::Lists(self.lists()));
    }

    pub(super) fn leave(&mut self, id: MessageId) {
        let found = self.mails.iter().find(|(one, _)| *one == id);
        if let Some(address) = found.map(|(_, mail)| sender(&mail.message).1) {
            self.left.push(address);
            self.show_lists();
        }
    }
}
