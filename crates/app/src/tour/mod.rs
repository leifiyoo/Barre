//! A few large questions after the first account. Every answer applies at once.

mod stage;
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
use crate::welcome::Backdrop;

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
    Done,
}

/// Which questions come.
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

/// The questions of a round, in their order.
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
        (!settings.app_lock, Question::Lock),
        (true, Question::Autostart),
        (true, Question::Images),
        (mail_app, Question::MailApp),
        (statistics, Question::Statistics),
        (true, Question::Done),
    ];
    let asked = all.into_iter().filter(|(asked, _)| *asked);
    asked.map(|(_, question)| question).collect()
}

pub struct Tour {
    model: Entity<Model>,
    questions: Vec<Question>,
    at: usize,
    /// The answer under the pointer, which the picture shows.
    hovered: Option<bool>,
    /// The two fields, after a yes to the passphrase.
    form: Option<(Entity<PassphraseForm>, Subscription)>,
    focus: FocusHandle,
    backdrop: Backdrop,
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
            at: 0,
            hovered: None,
            form: None,
            focus,
            backdrop: Backdrop::default(),
            started: Instant::now(),
            leaving: None,
            closing: None,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.questions.is_empty()
    }

    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
    }

    fn question(&self) -> Question {
        self.questions
            .get(self.at)
            .copied()
            .unwrap_or(Question::Done)
    }

    /// The yes or no to the question on screen.
    pub fn answer(&mut self, yes: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.leaving.is_some() {
            return;
        }
        match self.question() {
            Question::Accounts if yes => return cx.emit(TourEvent::AddAccount),
            Question::Lock if yes => return self.ask_passphrase(window, cx),
            Question::Autostart => {
                change(&self.model, cx, |settings| {
                    settings.start_with_windows = yes
                });
            }
            Question::Images => change(&self.model, cx, |settings| {
                settings.remote_images = match yes {
                    true => RemoteImages::Always,
                    false => RemoteImages::Ask,
                };
            }),
            Question::MailApp if yes => choose_mail_app(&self.model, cx),
            Question::Statistics => change(&self.model, cx, |settings| {
                settings.share_statistics = Some(yes);
            }),
            Question::Accounts | Question::Lock | Question::MailApp | Question::Done => {}
        }
        self.next(window, cx);
    }

    fn ask_passphrase(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.clone();
        let form = cx.new(|cx| PassphraseForm::new(model, window, cx));
        let set = cx.subscribe_in(&form, window, |this, _, _: &PassphraseSet, window, cx| {
            this.next(window, cx);
        });
        self.form = Some((form, set));
        cx.notify();
    }

    fn next(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.at + 1 >= self.questions.len() {
            return self.leave(cx);
        }
        self.go(self.at + 1, window, cx);
    }

    /// One question back. A passphrase form closes first.
    pub fn back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.leaving.is_some() {
            return;
        }
        match self.form {
            Some(_) => self.go(self.at, window, cx),
            None if self.at > 0 => self.go(self.at - 1, window, cx),
            None => {}
        }
    }

    fn go(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.at = at;
        self.form = None;
        self.hovered = None;
        window.focus(&self.focus, cx);
        cx.notify();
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
