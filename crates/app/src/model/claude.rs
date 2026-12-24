//! What Claude was asked, and what it said.

use barre_core::protocol::{Asked, Command, Question};
use barre_core::secrecy::SecretString;

use super::Model;

/// About the open message, so there is one at most.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Summary {
    Coming,
    Here(String),
    Failed(String),
}

/// A key that was just entered.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum AiKey {
    #[default]
    None,
    Checking,
    Refused(String),
}

impl Model {
    /// Sends the open message to Claude. Only a click may lead here.
    pub fn summarize(&mut self) {
        let (Some(id), Some(opened)) = (self.open, &self.opened) else {
            return;
        };
        let message = &opened.message;
        let from = message.headers.from.first();
        self.send(Command::Ask(Question::Summary {
            id,
            from: from.and_then(|from| from.name.clone()).unwrap_or_default(),
            subject: message.headers.subject.clone(),
            text: message.text.clone(),
        }));
        self.summary = Some(Summary::Coming);
    }

    pub fn close_summary(&mut self) {
        let waits = self.summary.take() == Some(Summary::Coming);
        if let (true, Some(id)) = (waits, self.open) {
            self.send(Command::StopAsking(Asked::Summary(id)));
        }
    }

    pub(super) fn answered(&mut self, asked: Asked, answer: Result<String, String>) {
        // The composer takes its own. Without a summary on screen, the user
        // closed it already.
        if self.open.map(Asked::Summary) == Some(asked) && self.summary.is_some() {
            self.summary = Some(match answer {
                Ok(text) => Summary::Here(text),
                Err(reason) => Summary::Failed(reason),
            });
        }
    }

    pub fn try_ai_key(&mut self, key: SecretString) {
        self.ai_key = AiKey::Checking;
        self.send(Command::SetAiKey(Some(key)));
    }
}
