//! Answers an invitation by mail.

use barre_mime::{Address, Answer, Draft, ParseOptions, reply_file};

use super::connect::Connect;
use super::run::Core;
use super::unsubscribe::{TICKET, sender};
use crate::protocol::{MessageId, Outgoing};
use crate::sync::changes::now;

impl<C: Connect> Core<C> {
    pub async fn answer_invite(
        &mut self,
        id: MessageId,
        answer: Answer,
        queued: async_channel::Sender<()>,
    ) {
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
        let invite = message.invite;
        let Some((title, rsvp)) = invite.and_then(|one| Some((one.title, one.rsvp?))) else {
            return self.say("This invitation asks for no answer.");
        };
        let everybody = message.headers.to.iter().chain(&message.headers.cc);
        let from = sender(&account, everybody);
        let file = reply_file(&rsvp, &from.email, answer, &title, now());
        let word = answer.word();
        let mail = Outgoing {
            draft: Draft {
                to: vec![Address {
                    name: None,
                    email: rsvp.organizer,
                }],
                subject: format!("{word}: {title}"),
                text: format!("{word}: {title}"),
                files: vec![file],
                from,
                ..Draft::default()
            },
            ..Outgoing::default()
        };
        // A failure says why on its own.
        if self.send_mail(TICKET, mail).await {
            // The reader may already be gone.
            let _ = queued.try_send(());
        }
    }
}
