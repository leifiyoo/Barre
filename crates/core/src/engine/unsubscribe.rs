//! Leaves a mailing list in the way that the mail names.

use barre_mime::{Address, Draft, ParseOptions, Unsubscribe};

use super::connect::Connect;
use super::lists::{note_left, read_lists};
use super::run::Core;
use crate::protocol::{Account, AccountId, Event, MessageId, Notice, Outgoing, Ticket};

/// Lists that are being left at the same time.
const MOST: usize = 8;
/// No composer has it, so the window does not look for one.
const TICKET: Ticket = Ticket(u64::MAX);

impl<C: Connect> Core<C> {
    pub async fn unsubscribe(&mut self, id: MessageId) {
        let read = self.views.run(move |views| {
            let (accounts, facts) = {
                let store = views.store();
                (store.accounts()?, store.facts(id)?)
            };
            let account = facts.and_then(|facts| {
                let mut all = accounts.into_iter();
                all.find(|account| account.id == facts.account)
            });
            let message = views.read_body(id, ParseOptions::default())?;
            Ok(account.zip(message.and_then(Result::ok)))
        });
        let (account, message) = match read.await {
            Ok(Some(read)) => read,
            Ok(None) => return self.say("This message is no longer on this computer."),
            Err(error) => return self.fail(&error),
        };
        let list = message.headers.from.first();
        let list = list.map(|from| (account.id, from.email.clone()));
        match message.headers.unsubscribe {
            Some(Unsubscribe::OneClick(url)) => self.one_click(url, list),
            Some(Unsubscribe::Mail { to, subject }) => {
                let everybody = message.headers.to.iter().chain(&message.headers.cc);
                let from = sender(&account, everybody);
                self.send_mail(TICKET, letter(from, to, subject)).await;
                note_left(&self.views, &self.events, list).await;
                read_lists(&self.views, &self.events).await;
            }
            // The window opens pages, and it knows when to ask before.
            Some(Unsubscribe::Page(_)) | None => {
                self.say("This message names no way to unsubscribe from here.");
            }
        }
    }

    fn one_click(&mut self, url: String, list: Option<(AccountId, String)>) {
        while self.leaving.try_join_next().is_some() {}
        if self.leaving.len() >= MOST {
            return self.say("Barre is still leaving other lists. Try again in a moment.");
        }
        let (connect, events) = (self.connect.clone(), self.events.clone());
        let views = self.views.clone();
        self.leaving.spawn(async move {
            let done = connect.one_click(url).await;
            if done.is_ok() {
                note_left(&views, &events, list).await;
                read_lists(&views, &events).await;
            }
            let notice = match done {
                Ok(()) => Notice::Done("Unsubscribed.".into()),
                Err(error) => Notice::Error(format!("You are still subscribed. {error}")),
            };
            // Fails only when the window is gone.
            let _ = events.try_send(Event::Notice(notice));
        });
    }
}

/// The address that is on the list, if the mail names it. Otherwise the list
/// would not know who leaves.
fn sender<'a>(account: &Account, mut everybody: impl Iterator<Item = &'a Address>) -> Address {
    let mut from = account.as_sender();
    let mine = |one: &&Address| {
        let same = |alias: &String| alias.eq_ignore_ascii_case(&one.email);
        account.aliases.iter().any(same)
    };
    if let Some(alias) = everybody.find(mine) {
        from.email.clone_from(&alias.email);
    }
    from
}

fn letter(from: Address, to: String, subject: String) -> Outgoing {
    let to = Address {
        name: None,
        email: to,
    };
    Outgoing {
        draft: Draft {
            from,
            to: vec![to],
            text: "Please take this address off the list.".into(),
            subject,
            ..Draft::default()
        },
        ..Outgoing::default()
    }
}
