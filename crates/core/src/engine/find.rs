//! Looking for mail, here and on the servers.

use std::time::Duration;

use barre_net::SearchFor;
use tokio::sync::oneshot;
use tokio::time::{Instant, timeout_at};

use super::connect::Connect;
use super::report::Report;
use super::run::Core;
use crate::protocol::{Event, MessageId, View};
use crate::search::{Query, parse_query};
use crate::sync::Job;

/// For all servers together. One that is busy with a large sync answers between
/// two steps of it.
const PATIENCE: Duration = Duration::from_secs(90);

/// What the servers found for one search.
pub(super) struct Elsewhere {
    pub words: String,
    pub found: Vec<MessageId>,
    /// A sentence, if a server gave no answer.
    pub problem: Option<String>,
}

impl<C: Connect> Core<C> {
    pub async fn find(&self, words: String) {
        let asked = words.clone();
        let found = self.views.run(move |views| Ok(views.store().find(&asked)?));
        match found.await {
            Ok(rows) => self.emit(Event::Found(words, rows)),
            Err(error) => self.fail(&error),
        }
    }

    /// Asks all servers at once. A new search ends the one before.
    pub fn search_server(&mut self, words: String) {
        if let Some(before) = self.looking.take() {
            before.abort();
        }
        let wanted = wanted(parse_query(&words));
        let asked = self.running.iter().map(|(id, one)| {
            let (done, answer) = oneshot::channel();
            // If it is not taken, the answer ends at once.
            let _ = one.jobs.try_send(Job::Search(wanted.clone(), done));
            (*id, answer)
        });
        let asked: Vec<_> = asked.collect();
        let (views, reports) = (self.views.clone(), self.reports.clone());
        self.looking = Some(tokio::spawn(async move {
            let end = Instant::now() + PATIENCE;
            let (mut found, mut answered) = (Vec::new(), Vec::new());
            for (id, answer) in asked {
                if let Ok(Ok(some)) = timeout_at(end, answer).await {
                    found.extend(some);
                    answered.push(id);
                }
            }
            let silent = views.run(move |views| {
                let accounts = views.store().accounts()?.into_iter();
                let silent = accounts.filter(|account| !answered.contains(&account.id));
                Ok(silent.map(|account| account.name).collect::<Vec<_>>())
            });
            let silent = silent.await.unwrap_or_default();
            let problem = (!silent.is_empty()).then(|| {
                format!(
                    "Not searched, because there is no connection: {}.",
                    silent.join(", ")
                )
            });
            // Fails only when the engine is going away.
            let _ = reports.try_send(Report::Searched(Elsewhere {
                words,
                found,
                problem,
            }));
        }));
    }

    pub async fn searched(&mut self, answer: Elsewhere) {
        self.emit(Event::Searched {
            words: answer.words.clone(),
            problem: answer.problem.clone(),
        });
        let shown = self.view == View::Search(answer.words.clone());
        self.elsewhere = Some(answer);
        if shown {
            self.show_rows().await;
        }
    }

    /// What the servers found for the search on screen.
    pub fn found_elsewhere(&self) -> Vec<MessageId> {
        match (&self.view, &self.elsewhere) {
            (View::Search(words), Some(one)) if one.words == *words => one.found.clone(),
            _ => Vec::new(),
        }
    }
}

/// Servers cannot look for attachments.
fn wanted(query: Query) -> SearchFor {
    SearchFor {
        text: query.words,
        from: query.from,
        to: query.to,
        before: query.before,
        since: query.after,
    }
}
