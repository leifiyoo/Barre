//! Looking for new mail because the user asked for it.

use std::time::Duration;

use tokio::sync::oneshot;
use tokio::time::{Instant, timeout_at};

use super::connect::Connect;
use super::report::Report;
use super::run::Core;
use crate::protocol::{AccountId, Event};
use crate::sync::Job;

/// For all servers together. A large sync goes on after that.
const PATIENCE: Duration = Duration::from_secs(60);

impl<C: Connect> Core<C> {
    /// Asks all servers at once. An account that waits for the user is left out: the same
    /// password again could lock it.
    pub fn look_for_mail(&mut self) {
        // Its answer stands for this one too.
        if self
            .refreshing
            .as_ref()
            .is_some_and(|task| !task.is_finished())
        {
            return;
        }
        let asked = self.running.iter().map(|(id, one)| {
            let (done, answer) = oneshot::channel();
            // If it is not taken, the answer ends at once.
            let _ = one.jobs.try_send(Job::Refresh(done));
            (*id, answer)
        });
        let asked: Vec<_> = asked.collect();
        let reports = self.reports.clone();
        self.refreshing = Some(tokio::spawn(async move {
            let end = Instant::now() + PATIENCE;
            let mut silent = Vec::new();
            for (id, answer) in asked {
                if !matches!(timeout_at(end, answer).await, Ok(Ok(()))) {
                    silent.push(id);
                }
            }
            // Fails only when the engine is going away.
            let _ = reports.try_send(Report::Refreshed(silent));
        }));
    }

    /// The list comes first, so that the end is really the end.
    pub async fn refreshed(&mut self, silent: Vec<AccountId>) {
        self.refresh().await;
        if !silent.is_empty() {
            let accounts = self.views.run(|views| Ok(views.store().accounts()?));
            let accounts = accounts.await.unwrap_or_default();
            // One that stopped meanwhile says why in its banner.
            let names = accounts.iter().filter(|account| {
                silent.contains(&account.id) && !self.problems.contains_key(&account.id)
            });
            let names: Vec<_> = names.map(|account| account.name.as_str()).collect();
            if !names.is_empty() {
                self.say(format!("No connection to {}.", names.join(", ")));
            }
        }
        self.emit(Event::Refreshed);
    }
}
