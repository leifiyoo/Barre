//! Whom the user trusts and whom not.

use super::changes::Undo;
use super::connect::Connect;
use super::run::Core;
use crate::protocol::{Account, Event, MessageId, Role};
use crate::store::Target;

const SPAM: Target = Target::Role(Role::Spam);

impl<C: Connect> Core<C> {
    pub async fn trust(&mut self, address: String) {
        let mut settings = self.settings.clone();
        remove(&mut settings.blocked_senders, &address);
        if !contains(&settings.trusted_senders, &address) {
            settings.trusted_senders.push(address);
        }
        self.set_settings(settings).await;
        // It may be from them, and then its pictures load now.
        if let Some(id) = self.open.filter(|id| !id.is_file()) {
            self.open_message(id);
        }
    }

    /// Their new mail goes to spam from now on, and what is in the inbox too.
    pub async fn block(&mut self, address: String) {
        let accounts = self.views.run(|views| Ok(views.store().accounts()?)).await;
        match accounts {
            Ok(accounts) if Account::owner(&accounts, &address).is_some() => {
                return self.say("This is your own address.");
            }
            Ok(_) => {}
            Err(error) => return self.fail(&error),
        }
        let mut settings = self.settings.clone();
        remove(&mut settings.trusted_senders, &address);
        if !contains(&settings.blocked_senders, &address) {
            settings.blocked_senders.push(address.clone());
        }
        self.set_settings(settings).await;
        let sender = [address.clone()];
        let moves = self.views.run(move |views| {
            let mut store = views.store();
            let ids = store.inbox_mail_from(&sender)?;
            Ok(store.shift(&ids, None, SPAM)?)
        });
        let moves = match moves.await {
            Ok(moves) => moves,
            Err(error) => return self.fail(&error),
        };
        if moves.without_folder {
            self.say("This account has no spam folder, so the mail stays where it is.");
        }
        self.undo = Some(Undo::Block(address, moves.moved));
        self.emit(Event::Undoable {
            what: "Sender blocked".into(),
            sent: None,
        });
        self.push();
        self.refresh().await;
    }

    pub async fn unblock(&mut self, address: &str) {
        let mut settings = self.settings.clone();
        remove(&mut settings.blocked_senders, address);
        self.set_settings(settings).await;
    }

    /// Moves new mail from blocked senders to spam. Gives back the others.
    pub async fn sort_out(&mut self, mut new: Vec<MessageId>) -> Vec<MessageId> {
        if self.settings.blocked_senders.is_empty() {
            return new;
        }
        let blocked = self.settings.blocked_senders.clone();
        let among = new.clone();
        let moved = self.views.run(move |views| {
            let mut store = views.store();
            let mut ids = store.inbox_mail_from(&blocked)?;
            ids.retain(|id| among.contains(id));
            store.shift(&ids, None, SPAM)?;
            Ok(ids)
        });
        match moved.await {
            Ok(moved) if moved.is_empty() => {}
            Ok(moved) => {
                new.retain(|id| !moved.contains(id));
                self.push();
                self.refresh_soon();
            }
            Err(error) => self.fail(&error),
        }
        new
    }
}

fn contains(addresses: &[String], address: &str) -> bool {
    addresses
        .iter()
        .any(|one| one.eq_ignore_ascii_case(address))
}

fn remove(addresses: &mut Vec<String>, address: &str) {
    addresses.retain(|one| !one.eq_ignore_ascii_case(address));
}
