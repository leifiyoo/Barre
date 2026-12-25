//! Reminds the user of sent mail that nobody answered.

use super::connect::Connect;
use super::run::Core;
use crate::notify::unanswered;
use crate::protocol::{Event, MessageId};
use crate::sync::now;

impl<C: Connect> Core<C> {
    pub async fn remind_due(&mut self) {
        let due = self.views.run(|views| Ok(views.store().remind_due(now())?));
        match due.await {
            Ok(due) if due.is_empty() => {}
            Ok(due) => {
                self.refresh().await;
                let show = self.settings.notification_details;
                let told: Vec<_> = due
                    .into_iter()
                    .filter(|(_, _, notify)| *notify)
                    .map(|(id, subject, _)| unanswered(id, &subject, show))
                    .collect();
                if !told.is_empty() {
                    self.emit(Event::NewMail(told));
                }
            }
            Err(error) => self.fail(&error),
        }
    }

    pub async fn dismiss_reminders(&mut self, ids: Vec<MessageId>) {
        let done = self.write(move |views| Ok(views.store().forget_reminders(&ids)?));
        if done.await {
            self.plan_wake().await;
            self.refresh().await;
        }
    }
}
