//! Puts mail away and brings it back.

use std::time::Duration;

use tokio::time::Instant;

use super::changes::Undo;
use super::connect::Connect;
use super::run::Core;
use crate::protocol::{Event, Flag, MessageId};
use crate::sync::now;

/// The clock of the computer can jump, and a timer stands still while it
/// sleeps. So a long wait is checked in steps.
const STEP: Duration = Duration::from_secs(30);

impl<C: Connect> Core<C> {
    pub async fn snooze(&mut self, ids: Vec<MessageId>, until: i64) {
        let done = self
            .views
            .run(move |views| Ok(views.store().snooze(&ids, until)?));
        match done.await {
            Ok(snoozed) if snoozed.is_empty() => {
                self.say("Only mail in an inbox can be snoozed.");
            }
            Ok(snoozed) => {
                self.undo = Some(Undo::Snooze(snoozed));
                self.emit(Event::Undoable {
                    what: "Snoozed".into(),
                    sent: None,
                });
                self.plan_wake().await;
                self.refresh().await;
            }
            Err(error) => self.fail(&error),
        }
    }

    /// The user asked, so it is not announced and stays read.
    pub async fn unsnooze(&mut self, ids: Vec<MessageId>) {
        let done = self.write(move |views| {
            views.store().wake(&ids, now())?;
            Ok(())
        });
        if done.await {
            self.plan_wake().await;
            self.refresh().await;
        }
    }

    /// Brings back what is due: unread, at the top and announced.
    pub async fn wake_due(&mut self) {
        let woken = self.views.run(|views| {
            let mut store = views.store();
            let woken = store.wake_due(now())?;
            store.flag(&woken, Flag::Seen, false)?;
            Ok(woken)
        });
        match woken.await {
            Ok(woken) if woken.is_empty() => {}
            Ok(woken) => {
                self.push();
                self.refresh().await;
                self.announce(woken, true).await;
            }
            Err(error) => self.fail(&error),
        }
        self.remind_due().await;
        self.plan_wake().await;
    }

    /// An answer brings the whole conversation back.
    pub async fn wake_answered(&mut self, new: &[MessageId]) {
        let new = new.to_vec();
        let done = self.write(move |views| Ok(views.store().wake_answered(&new, now())?));
        if done.await {
            self.plan_wake().await;
            self.refresh_soon();
        }
    }

    /// Sets the timer for the next snoozed mail.
    pub async fn plan_wake(&mut self) {
        let next = self.views.run(|views| {
            let store = views.store();
            let both = [store.next_wake()?, store.next_reminder()?];
            Ok(both.into_iter().flatten().min())
        });
        self.wake_at = match next.await {
            Ok(next) => next.map(|due| {
                let wait = Duration::from_secs(u64::try_from(due - now()).unwrap_or(0));
                Instant::now() + wait.clamp(Duration::from_secs(1), STEP)
            }),
            Err(error) => {
                self.fail(&error);
                None
            }
        };
    }
}
