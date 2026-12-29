//! One page of plain lines after the first account. Every change applies at once.

#[cfg(test)]
mod tests;
mod view;
mod words;

use std::time::{Duration, Instant};

use barre_core::protocol::{RemoteImages, Settings};
use gpui::{AppContext, Context, Entity, EventEmitter, FocusHandle, Subscription, Task, Window};

use crate::lock::{PassphraseForm, PassphraseSet};
use crate::model::Model;
use crate::settings::{change, choose_mail_app};
use crate::ui::silk::Silk;

/// How long the page takes to lift away from the mail.
const LIFT: Duration = Duration::from_millis(500);

/// Only Windows lets the program say that it can be the mail app. The tests walk
/// through the question on every system.
const OFFERS_MAIL_APP: bool = cfg!(any(windows, test));

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Question {
    Accounts,
    Lock,
    Autostart,
    Images,
    MailApp,
    Statistics,
}

/// Which lines come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Round {
    /// After the first account: all that have no answer yet.
    First,
    /// Asked for again: all of them.
    Again,
    /// For whoever used Barre before there were questions: only what needs a yes.
    Consent,
}

pub enum TourEvent {
    AddAccount,
    Closed,
}

/// The lines of a round, in their order.
pub fn questions(
    round: Round,
    settings: &Settings,
    mail_app: bool,
    counted: bool,
) -> Vec<Question> {
    let again = round == Round::Again;
    let statistics = counted && (again || settings.share_statistics.is_none());
    if round == Round::Consent {
        return statistics
            .then_some(Question::Statistics)
            .into_iter()
            .collect();
    }
    let all = [
        (true, Question::Accounts),
        (true, Question::Autostart),
        (true, Question::Images),
        (!settings.app_lock, Question::Lock),
        (mail_app, Question::MailApp),
        (statistics, Question::Statistics),
    ];
    let asked = all.into_iter().filter(|(asked, _)| *asked);
    asked.map(|(_, question)| question).collect()
}

pub struct Tour {
    model: Entity<Model>,
    questions: Vec<Question>,
    /// The two fields, after a yes to the passphrase.
    form: Option<(Entity<PassphraseForm>, Subscription)>,
    focus: FocusHandle,
    silk: Silk,
    started: Instant,
    /// When the page began to lift.
    leaving: Option<Instant>,
    closing: Option<Task<()>>,
}

impl EventEmitter<TourEvent> for Tour {}

impl Tour {
    pub fn new(
        model: Entity<Model>,
        round: Round,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let state = model.read(cx);
        let mail_app = OFFERS_MAIL_APP && (state.real || cfg!(test));
        let questions = questions(round, &state.settings, mail_app, state.statistics);
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Self {
            model,
            questions,
            form: None,
            focus,
            silk: Silk::default(),
            started: Instant::now(),
            leaving: None,
            closing: None,
        }
    }

    /// It lifts, and the mail shows below.
    pub fn is_leaving(&self) -> bool {
        self.leaving.is_some()
    }

    pub fn is_empty(&self) -> bool {
        self.questions.is_empty()
    }

    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
    }

    /// A click on the field of a line.
    pub fn change(&mut self, question: Question, window: &mut Window, cx: &mut Context<Self>) {
        if self.leaving.is_some() {
            return;
        }
        let settings = &self.model.read(cx).settings;
        match question {
            Question::Accounts => cx.emit(TourEvent::AddAccount),
            // Taking it off again needs the passphrase, which Settings asks for.
            Question::Lock if !settings.app_lock => self.ask_passphrase(window, cx),
            Question::Lock => {}
            Question::Autostart => change(&self.model, cx, |settings| {
                settings.start_with_windows = !settings.start_with_windows;
            }),
            Question::Images => change(&self.model, cx, |settings| {
                settings.remote_images = match settings.remote_images {
                    RemoteImages::Always => RemoteImages::Ask,
                    _ => RemoteImages::Always,
                };
            }),
            Question::MailApp => choose_mail_app(&self.model, cx),
            Question::Statistics => change(&self.model, cx, |settings| {
                settings.share_statistics = Some(settings.share_statistics != Some(true));
            }),
        }
        cx.notify();
    }

    fn ask_passphrase(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.clone();
        let form = cx.new(|cx| PassphraseForm::new(model, window, cx));
        let set = cx.subscribe_in(&form, window, |this, _, _: &PassphraseSet, window, cx| {
            this.back(window, cx);
        });
        self.form = Some((form, set));
        cx.notify();
    }

    /// Closes the passphrase fields.
    pub fn back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.form.take().is_some() {
            window.focus(&self.focus, cx);
            cx.notify();
        }
    }

    /// The end of the page. What it showed as "No" is the answer then.
    pub fn done(&mut self, cx: &mut Context<Self>) {
        if self.leaving.is_some() {
            return;
        }
        let unanswered = self.model.read(cx).settings.share_statistics.is_none();
        if unanswered && self.questions.contains(&Question::Statistics) {
            change(&self.model, cx, |settings| {
                settings.share_statistics = Some(false);
            });
        }
        self.leave(cx);
    }

    fn leave(&mut self, cx: &mut Context<Self>) {
        self.leaving = Some(Instant::now());
        let wait = match cx.reduce_motion() {
            true => Duration::ZERO,
            false => LIFT,
        };
        let clock = cx.background_executor().clone();
        self.closing = Some(cx.spawn(async move |this, cx| {
            clock.timer(wait).await;
            // Fails only when the window is gone.
            let _ = this.update(cx, |_, cx| cx.emit(TourEvent::Closed));
        }));
        cx.notify();
    }
}
