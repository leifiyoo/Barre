//! The AI: how it is connected, what it was asked, and what it said.

use barre_core::protocol::{AiLogin, Asked, Command, Question};
use barre_i18n::translate;

use super::Model;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    Coming,
    Here(String),
    Failed(String),
}

impl From<Result<String, String>> for Said {
    fn from(answer: Result<String, String>) -> Self {
        match answer {
            Ok(text) => Self::Here(text),
            Err(reason) => Self::Failed(translate(&reason).into_owned()),
        }
    }
}

/// About the open message, so there is one at most.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    pub said: Said,
    /// What the user asked after it.
    pub more: Vec<(String, Said)>,
}

impl Summary {
    pub fn waits(&self) -> bool {
        let last = self.more.last().map_or(&self.said, |(_, said)| said);
        *last == Said::Coming
    }
}

/// One of the ways to an AI, as the settings list them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiWay {
    ChatGpt,
    ClaudeCode,
    OpenRouter,
    Ollama,
    Key,
}

impl AiWay {
    fn of(login: &AiLogin) -> Self {
        match login {
            AiLogin::ChatGpt => Self::ChatGpt,
            AiLogin::ClaudeCode => Self::ClaudeCode,
            AiLogin::OpenRouter => Self::OpenRouter,
            AiLogin::Ollama => Self::Ollama,
            AiLogin::Key(_) => Self::Key,
        }
    }

    /// The user finishes it there.
    pub fn is_in_browser(self) -> bool {
        matches!(self, Self::ChatGpt | Self::OpenRouter)
    }
}

/// The AI that the user wants to connect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connecting {
    pub way: AiWay,
    /// Why it did not work. `None` while it is tried.
    pub refused: Option<String>,
}

impl Model {
    /// Sends the open message to the AI. Only a click may lead here, or opening
    /// it while the user has that turned on.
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
        self.summary = Some(Summary {
            said: Said::Coming,
            more: Vec::new(),
        });
    }

    /// Asks something else about the open message. False if there is nothing to
    /// ask, or an answer is still on its way.
    pub fn ask_more(&mut self, question: &str) -> bool {
        let question = question.trim();
        let (Some(id), Some(opened), Some(summary)) = (self.open, &self.opened, &mut self.summary)
        else {
            return false;
        };
        let Said::Here(said) = &summary.said else {
            return false;
        };
        if question.is_empty() || summary.waits() {
            return false;
        }
        let message = &opened.message;
        let from = message.headers.from.first();
        let before = summary.more.iter().filter_map(|(question, said)| {
            let Said::Here(answer) = said else {
                return None;
            };
            Some((question.clone(), answer.clone()))
        });
        let asked = Question::More {
            id,
            from: from.and_then(|from| from.name.clone()).unwrap_or_default(),
            subject: message.headers.subject.clone(),
            text: message.text.clone(),
            summary: said.clone(),
            before: before.collect(),
            question: question.to_owned(),
        };
        summary.more.push((question.to_owned(), Said::Coming));
        self.send(Command::Ask(asked));
        true
    }

    /// Asks the last question once more if it failed.
    pub fn ask_again(&mut self) {
        let more = self.summary.as_mut().map(|summary| &mut summary.more);
        let failed = more.and_then(|more| more.pop_if(|(_, said)| matches!(said, Said::Failed(_))));
        if let Some((question, _)) = failed {
            self.ask_more(&question);
        }
    }

    pub fn close_summary(&mut self) {
        let waits = self.summary.take().is_some_and(|summary| summary.waits());
        if let (true, Some(id)) = (waits, self.open) {
            self.send(Command::StopAsking(Asked::Summary(id)));
        }
    }

    pub(super) fn answered(&mut self, asked: Asked, answer: Result<String, String>) {
        // The composer takes its own. Without a summary on screen, the user
        // closed it already.
        let (Some(id), Some(summary)) = (self.open, &mut self.summary) else {
            return;
        };
        if asked == Asked::Summary(id) {
            summary.said = answer.into();
        } else if asked == Asked::More(id)
            && let Some((_, said)) = summary.more.last_mut()
        {
            *said = answer.into();
        }
    }

    pub fn connect_ai(&mut self, login: AiLogin) {
        self.connecting = Some(Connecting {
            way: AiWay::of(&login),
            refused: None,
        });
        self.send(Command::ConnectAi(login));
    }

    pub fn stop_connecting(&mut self) {
        self.connecting = None;
        self.send(Command::StopConnectingAi);
    }

    /// To connect an AI there.
    pub fn waits_for_browser(&self) -> bool {
        let connecting = self.connecting.as_ref();
        connecting.is_some_and(|one| one.way.is_in_browser() && one.refused.is_none())
    }

    pub(super) fn ai_refused(&mut self, reason: String) {
        if let Some(connecting) = &mut self.connecting {
            connecting.refused = Some(translate(&reason).into_owned());
        }
    }
}
