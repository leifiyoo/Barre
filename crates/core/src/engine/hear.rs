//! What the accounts report.

use super::connect::Connect;
use super::report::Report;
use super::run::Core;
use crate::protocol::{AccountId, Event, Notice};

impl<C: Connect> Core<C> {
    pub async fn hear(&mut self, report: Report) {
        match report {
            Report::Changed => {
                // A mail that was just sent may have a reminder to wait for.
                self.plan_wake().await;
                self.refresh_soon();
                self.summarize_new();
            }
            Report::New(new) => {
                self.wake_answered(&new).await;
                let new = self.sort_out(new).await;
                self.filter(&new).await;
                self.announce(new, false).await;
                self.summarize_new();
            }
            Report::Refused(reason) => self.say(reason),
            Report::Checked(number, found) => self.checked(number, *found).await,
            Report::Searched(answer) => self.searched(answer).await,
            Report::Refreshed(silent) => self.refreshed(silent).await,
            Report::AiNamed(app) => self.keep_ai_name(app).await,
            Report::AiConnected(number, ai) => self.ai_connected(number, *ai).await,
            Report::Online(id) => {
                self.offline.remove(&id);
                self.tell_offline();
                self.send_waiting(id).await;
            }
            Report::Offline(id, reason) => {
                // Said once, not after each try.
                if self.offline.insert(id)
                    && let Some(reason) = reason
                {
                    self.say(reason);
                }
                self.tell_offline();
            }
            Report::Trouble(sentence) => {
                // Said once, not after each try.
                if self.trouble.as_ref() != Some(&sentence) {
                    self.say(&sentence);
                    self.trouble = Some(sentence);
                }
            }
            // It can come late, from before the user signed in again.
            Report::Stopped(id, run, _)
                if self.running.get(&id).is_none_or(|one| one.run != run) => {}
            Report::Stopped(id, _, state) => {
                self.running.remove(&id);
                self.offline.remove(&id);
                self.problems.insert(id, state);
                self.tell_offline();
                self.refresh_soon();
            }
        }
    }

    /// What waited for the network goes out now.
    async fn send_waiting(&self, id: AccountId) {
        let back = self
            .views
            .run(move |views| Ok(views.store().network_back(id)?));
        match back.await {
            Ok(()) => self.wake_outboxes(),
            Err(error) => self.fail(&error),
        }
    }

    /// Offline is when no account gets through. One broken server is not.
    pub fn tell_offline(&mut self) {
        let all =
            !self.running.is_empty() && self.running.keys().all(|id| self.offline.contains(id));
        if all != self.said_offline {
            self.said_offline = all;
            self.emit(Event::Notice(match all {
                true => Notice::Offline,
                false => Notice::Online,
            }));
        }
    }
}
