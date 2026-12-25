//! `Ctrl A` on an open message marks all of it, and `Ctrl C` then copies all of it.
//! The library marks only what a pointer went over, so one more participant of the
//! selection stands for the whole mail. A press anywhere takes it away again, as it
//! does with every selection.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Context, HighlightStyle, HitboxBehavior, Hsla, IntoElement, Styled, Window, canvas,
};
use gpui_base::{TextSelection, TextSelectionHandle, TextSelectionRegistration};

use super::ReaderPane;
use super::head_text::details;
use crate::theme::Look;

/// The same as behind text that was marked with the pointer.
const TINT: f32 = 0.28;

#[derive(Default)]
pub struct All {
    /// Whether all is marked.
    pub marked: Rc<Cell<bool>>,
    /// Holds the text of the mail, so it goes when the mark goes.
    handle: Option<TextSelectionHandle>,
}

impl All {
    pub fn clear(&mut self) {
        self.marked.set(false);
        self.handle = None;
    }

    /// The color behind marked text, while all is marked.
    pub fn tint(&self, look: &Look) -> Option<Hsla> {
        self.marked.get().then(|| look.accent.opacity(TINT))
    }
}

/// `text` in the tint from end to end.
pub fn whole(text: &str, tint: Option<Hsla>) -> Vec<(std::ops::Range<usize>, HighlightStyle)> {
    let style = |color| HighlightStyle {
        background_color: Some(color),
        ..Default::default()
    };
    let tint = tint.filter(|_| !text.is_empty());
    tint.map(|color| (0..text.len(), style(color)))
        .into_iter()
        .collect()
}

impl ReaderPane {
    pub fn select_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(opened) = self.model.read(cx).opened.clone() else {
            return;
        };
        TextSelection::clear(window, cx);
        let headers = &opened.message.headers;
        let mut copied = headers.subject.clone();
        for (label, value) in details(headers) {
            copied.push_str(&format!("\n{label}: {}", value.replace('\n', ", ")));
        }
        copied.push_str("\n\n");
        copied.push_str(opened.message.text.trim());
        let handle = TextSelectionHandle::new(copied, cx);
        let marked = self.all.marked.clone();
        handle.clear_with(
            move |_: &mut App| {
                marked.set(false);
            },
            cx,
        );
        handle.set_local_selection(true, cx);
        self.all.marked.set(true);
        self.all.handle = Some(handle);
        cx.notify();
    }

    /// Takes part in the selection of the window, so that copying finds the text. It
    /// has to do so in every frame.
    pub(super) fn all_marked(&mut self) -> Option<impl IntoElement + use<>> {
        if !self.all.marked.get() {
            self.all.handle = None;
        }
        let handle = self.all.handle.clone()?;
        let part = canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |bounds, hitbox, window, cx| {
                let registration = TextSelectionRegistration::new(hitbox, bounds)
                    .with_document_order(0)
                    .with_text_bounds(Vec::new());
                handle.register(registration, window, cx);
            },
        );
        Some(part.absolute().size_0())
    }
}
