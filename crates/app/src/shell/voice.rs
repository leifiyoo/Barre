//! Speaking a mail: the panel, and the composer it ends in.

use std::sync::Arc;

use barre_core::protocol::OpenMail;
use gpui::{AnyElement, AppContext, Context, IntoElement, ParentElement, Styled, Window, div};
use gpui_component::WindowExt;

use super::Shell;
use crate::composer::Kind;
use crate::voice::{Ears, InventedEars, RealEars, VoiceEvent, VoicePane, Written};
use crate::{keys, places};

/// Invented mail and tests have no microphone to open.
pub(super) fn ears(demo: bool) -> Arc<dyn Ears> {
    let folder = places::speech().filter(|_| !demo && !cfg!(test));
    match folder {
        Some(folder) => Arc::new(RealEars { folder }),
        None => Arc::new(InventedEars),
    }
}

impl Shell {
    /// Opens the panel. Pressed again while it listens, ends the recording.
    pub(super) fn on_speak(
        &mut self,
        _: &keys::Speak,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some((pane, _)) = &self.voice {
            pane.update(cx, |pane, cx| pane.done(cx));
            return;
        }
        if !self.shows_mail() || window.has_active_dialog(cx) {
            return;
        }
        self.folders_open = false;
        let open = self.open_mail(cx);
        let (model, ears) = (self.model.clone(), self.ears.clone());
        let pane = cx.new(|cx| VoicePane::new(model, ears, open, window, cx));
        let events = cx.subscribe_in(&pane, window, |this, _, event, window, cx| {
            this.drop_voice(cx);
            window.focus(&this.focus, cx);
            if let VoiceEvent::Write(written) = event {
                this.write_spoken(written, window, cx);
            }
        });
        self.voice = Some((pane, events));
        cx.notify();
    }

    /// The mail that the user may be answering. Not a draft, which is their own.
    fn open_mail(&self, cx: &Context<Self>) -> Option<OpenMail> {
        let opened = self.model.read(cx).opened.as_ref()?;
        let headers = &opened.message.headers;
        (!opened.draft && self.writing.is_none()).then(|| OpenMail {
            from: headers
                .from
                .first()
                .map_or_else(String::new, |from| from.label().to_owned()),
            subject: headers.subject.clone(),
            text: opened.message.text.clone(),
        })
    }

    fn write_spoken(&mut self, written: &Written, window: &mut Window, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let answered = model.open.zip(model.opened.clone());
        let answered = answered.filter(|_| written.reply);
        let reply = answered.is_some();
        let mut start = match answered {
            Some((id, opened)) => self.answer_start(Kind::Reply, id, &opened, false, cx),
            None => {
                let mut new = self.empty_mail(cx);
                new.mail.draft.to.clone_from(&written.to);
                new.mail.draft.subject.clone_from(&written.subject);
                new
            }
        };
        // Above the signature and the answered message.
        start.mail.draft.text = format!("{}{}", written.text.trim(), start.mail.draft.text);
        start.unsaved = true;
        self.write(start, window, cx);
        if reply {
            self.write_below();
        }
        if let (Some(note), Some(writing)) = (&written.note, &self.writing) {
            let composer = writing.composer.clone();
            composer.update(cx, |composer, cx| composer.explain(note, cx));
        }
    }

    pub(super) fn voice_panel(&self) -> Option<AnyElement> {
        let (pane, _) = self.voice.as_ref()?;
        let place = div().absolute().inset_0().child(pane.clone());
        Some(place.into_any_element())
    }

    /// Ends listening and every question of it.
    pub(super) fn drop_voice(&mut self, cx: &mut Context<Self>) {
        if self.voice.take().is_some() {
            cx.notify();
        }
    }

    /// False if the panel was not open.
    pub(super) fn close_voice(&mut self, cx: &mut Context<Self>) -> bool {
        let Some((pane, _)) = &self.voice else {
            return false;
        };
        pane.clone().update(cx, |pane, cx| pane.close(cx));
        true
    }
}
