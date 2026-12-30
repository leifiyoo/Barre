//! `Ctrl A` on an open message marks all of it, and `Ctrl C` then copies all of it.
//! The library marks only what a pointer went over, so one more participant of the
//! selection stands for the whole mail. A press anywhere takes it away again, as it
//! does with every selection.

use std::cell::Cell;
use std::rc::Rc;

use barre_core::protocol::Opened;
use gpui::{
    App, Context, HighlightStyle, HitboxBehavior, Hsla, IntoElement, SharedString, Styled, Window,
    canvas,
};
use gpui_base::{TextSelection, TextSelectionHandle, TextSelectionRegistration};

use super::ReaderPane;
use super::head_text::details;
use crate::model::Design;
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

/// Copy the part the reader displayed. A separate plain-text MIME alternative
/// can have completely different words from the HTML shown to the user.
pub(super) enum CopyBody {
    Page(SharedString),
    Blocks(Rc<Opened>),
    Loading,
}

impl CopyBody {
    pub(super) fn words(&self) -> String {
        match self {
            Self::Page(words) => words.to_string(),
            Self::Blocks(opened) => barre_core::mime::from_blocks(&opened.message.body),
            Self::Loading => String::new(),
        }
    }
}

impl ReaderPane {
    pub(super) fn copy_body(&self, opened: Rc<Opened>, cx: &Context<Self>) -> CopyBody {
        let model = self.model.read(cx);
        if !model.as_text {
            match &model.design {
                Design::Drawn(sheet) => {
                    return self
                        .page_text
                        .as_ref()
                        .filter(|text| text.is_of(&sheet.lines))
                        .map_or(CopyBody::Loading, |text| CopyBody::Page(text.words.clone()));
                }
                Design::Coming => return CopyBody::Loading,
                Design::None => {}
            }
        }
        CopyBody::Blocks(opened)
    }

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
        copied.push_str(self.copy_body(opened, cx).words().trim());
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
