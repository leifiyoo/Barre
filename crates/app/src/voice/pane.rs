//! The steps from the microphone to a mail.

use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;

use barre_core::mime::Address;
use barre_core::protocol::{Asked, Command, OpenMail, Question, Spoken, Ticket};
use gpui::{
    AppContext, Context, Entity, EventEmitter, FocusHandle, Subscription, Task, Window,
};

use super::Written;
use super::ears::{Ear, Ears};
use super::people::{Judged, judge};
use crate::model::Model;
use crate::ui::glow::Glow;

/// As long as the microphone keeps what it hears.
const LONGEST: Duration = barre_sound::LONGEST;

pub enum VoiceEvent {
    Write(Box<Written>),
    Close,
}

pub(super) enum Step {
    /// The model has to be downloaded first. With the reason if that failed.
    Missing(Option<String>),
    Downloading(u8),
    Opening,
    Listening(Box<dyn Ear>),
    /// Words are written down, and the AI is asked. With the words once known.
    Writing(Option<String>),
    /// Waits for the known people of a name.
    Finding(String),
    Choosing(String, Vec<Address>),
    Failed(String),
}

/// The mail while its recipients are looked up.
#[derive(Default)]
struct Draft {
    written: Written,
    names: VecDeque<String>,
    unknown: Vec<String>,
}

pub struct VoicePane {
    model: Entity<Model>,
    ears: Arc<dyn Ears>,
    pub(super) step: Step,
    /// Who and about what the open mail is, for an answer.
    open: Option<OpenMail>,
    draft: Draft,
    /// The question to the AI that is not answered yet.
    asked: Option<Ticket>,
    pub(super) focus: FocusHandle,
    pub(super) glow: Glow,
    /// The loudness as it is drawn, which follows the real one gently.
    pub(super) shown: f32,
    pub(super) since: std::time::Instant,
    /// The one thing that runs: opening, downloading or understanding.
    work: Option<Task<()>>,
    _model: Subscription,
}

impl EventEmitter<VoiceEvent> for VoicePane {}

impl VoicePane {
    pub fn new(
        model: Entity<Model>,
        ears: Arc<dyn Ears>,
        open: Option<OpenMail>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let mut pane = Self {
            _model: cx.observe(&model, |this, _, cx| this.found(cx)),
            model,
            ears,
            step: Step::Missing(None),
            open,
            draft: Draft::default(),
            asked: None,
            focus,
            glow: Glow::default(),
            shown: 0.0,
            since: std::time::Instant::now(),
            work: None,
        };
        if pane.ears.ready() {
            pane.listen(cx);
        }
        pane
    }

    pub(super) fn megabytes(&self) -> u64 {
        self.ears.megabytes()
    }

    /// Whom an answer would go to.
    pub(super) fn answered(&self) -> Option<&str> {
        self.open.as_ref().map(|open| open.from.as_str())
    }

    pub(super) fn has_ai(&self, cx: &Context<Self>) -> bool {
        self.model.read(cx).settings.ai.is_some()
    }

    pub(super) fn download(&mut self, cx: &mut Context<Self>) {
        self.step = Step::Downloading(0);
        let ears = self.ears.clone();
        let (send, progress) = async_channel::unbounded();
        let done = cx.background_spawn(async move {
            let mut last = 0;
            ears.get_ready(&mut |percent| {
                if percent != last {
                    last = percent;
                    // Fails only when nobody watches any more.
                    let _ = send.try_send(percent);
                }
            })
        });
        self.work = Some(cx.spawn(async move |this, cx| {
            while let Ok(percent) = progress.recv().await {
                let shown = this.update(cx, |this, cx| {
                    this.step = Step::Downloading(percent);
                    cx.notify();
                });
                if shown.is_err() {
                    return;
                }
            }
            let done = done.await;
            // Fails only when the window is gone.
            let _ = this.update(cx, |this, cx| match done {
                Ok(()) => this.listen(cx),
                Err(reason) => {
                    this.step = Step::Missing(Some(reason));
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }

    pub(super) fn listen(&mut self, cx: &mut Context<Self>) {
        self.step = Step::Opening;
        self.draft = Draft::default();
        let ears = self.ears.clone();
        let opening = cx.background_spawn(async move { ears.listen() });
        self.work = Some(cx.spawn(async move |this, cx| {
            let opened = opening.await;
            let listening = this.update(cx, |this, cx| {
                let listens = opened.is_ok();
                this.step = match opened {
                    Ok(ear) => Step::Listening(ear),
                    Err(reason) => Step::Failed(reason),
                };
                cx.notify();
                listens
            });
            if !matches!(listening, Ok(true)) {
                return;
            }
            cx.background_executor().timer(LONGEST).await;
            let _ = this.update(cx, |this, cx| this.done(cx));
        }));
        cx.notify();
    }

    /// The user has said it all.
    pub fn done(&mut self, cx: &mut Context<Self>) {
        let step = std::mem::replace(&mut self.step, Step::Writing(None));
        let Step::Listening(ear) = step else {
            self.step = step;
            return;
        };
        let ears = self.ears.clone();
        let words = cx.background_spawn(async move { ears.words(&ear.stop()) });
        self.work = Some(cx.spawn(async move |this, cx| {
            let words = words.await;
            // Fails only when the window is gone.
            let _ = this.update(cx, |this, cx| this.understood(words, cx));
        }));
        cx.notify();
    }

    fn understood(&mut self, words: Result<String, String>, cx: &mut Context<Self>) {
        match words {
            Err(reason) => self.step = Step::Failed(reason),
            Ok(words) if words.is_empty() => {
                self.step = Step::Failed("Barre heard nothing. Speak a little louder.".into());
            }
            Ok(words) if self.has_ai(cx) => {
                let open = self.open.clone();
                let ticket = self.model.update(cx, |model, _| {
                    let ticket = model.next_ticket();
                    model.send(Command::Ask(Question::Voice {
                        ticket,
                        spoken: words.clone(),
                        open,
                    }));
                    ticket
                });
                self.asked = Some(ticket);
                self.step = Step::Writing(Some(words));
            }
            // Without an AI, what was said is the text.
            Ok(words) => {
                self.draft.written = Written {
                    reply: self.open.is_some(),
                    text: words,
                    ..Written::default()
                };
                self.finish(cx);
            }
        }
        cx.notify();
    }

    /// The AI answered some question, maybe this one.
    pub fn helped(
        &mut self,
        ticket: Ticket,
        answer: &Result<String, String>,
        cx: &mut Context<Self>,
    ) {
        if self.asked != Some(ticket) {
            return;
        }
        self.asked = None;
        let spoken = answer.clone().and_then(|answer| {
            Spoken::read(&answer)
                .ok_or_else(|| "The AI did not answer with a mail. Try again.".to_owned())
        });
        match spoken {
            Err(reason) => self.step = Step::Failed(reason),
            Ok(spoken) => {
                let reply = spoken.reply && self.open.is_some();
                self.draft = Draft {
                    written: Written {
                        reply,
                        subject: spoken.subject,
                        text: spoken.text,
                        ..Written::default()
                    },
                    // An answer goes to who wrote.
                    names: match reply {
                        true => VecDeque::new(),
                        false => spoken.to.into(),
                    },
                    unknown: Vec::new(),
                };
                self.next_name(cx);
            }
        }
        cx.notify();
    }

    fn next_name(&mut self, cx: &mut Context<Self>) {
        let Some(name) = self.draft.names.pop_front() else {
            return self.finish(cx);
        };
        self.step = Step::Finding(name.clone());
        self.model.update(cx, |model, cx| {
            // What an earlier question found does not count.
            model.suggested = Default::default();
            model.send(Command::Suggest(name));
            cx.notify();
        });
        cx.notify();
    }

    /// The model changed: the known people of a name may be there.
    fn found(&mut self, cx: &mut Context<Self>) {
        let Step::Finding(name) = &self.step else {
            return;
        };
        let (asked, people) = &self.model.read(cx).suggested;
        if asked != name {
            return;
        }
        let name = name.clone();
        match judge(&name, people) {
            Judged::Take(person) => {
                self.add(person);
                self.next_name(cx);
            }
            Judged::Choose(all) => self.step = Step::Choosing(name, all),
            Judged::Nobody => {
                self.draft.unknown.push(name);
                self.next_name(cx);
            }
        }
        cx.notify();
    }

    /// `None` leaves this name out.
    pub(super) fn choose(&mut self, person: Option<Address>, cx: &mut Context<Self>) {
        let Step::Choosing(name, _) = &self.step else {
            return;
        };
        match person {
            Some(person) => self.add(person),
            None => self.draft.unknown.push(name.clone()),
        }
        self.next_name(cx);
    }

    fn add(&mut self, person: Address) {
        let to = &mut self.draft.written.to;
        if !to.iter().any(|one| one.email == person.email) {
            to.push(person);
        }
    }

    fn finish(&mut self, cx: &mut Context<Self>) {
        let mut draft = std::mem::take(&mut self.draft);
        if !draft.unknown.is_empty() {
            let names = draft.unknown.join("”, “");
            draft.written.note =
                Some(format!("Check who it goes to: Barre left out “{names}”."));
        }
        cx.emit(VoiceEvent::Write(Box::new(draft.written)));
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        if let Some(ticket) = self.asked.take() {
            let model = self.model.read(cx);
            model.send(Command::StopAsking(Asked::Text(ticket)));
        }
        self.work = None;
        cx.emit(VoiceEvent::Close);
    }

    /// Enter does what the main button does.
    pub(super) fn enter(&mut self, cx: &mut Context<Self>) {
        match self.step {
            Step::Missing(_) => self.download(cx),
            Step::Listening(_) => self.done(cx),
            Step::Failed(_) => self.listen(cx),
            _ => {}
        }
    }
}
