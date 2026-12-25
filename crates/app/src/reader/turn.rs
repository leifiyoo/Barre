//! Turning to another message of the conversation without losing the place: the
//! line that was clicked stays where it is and unfolds there.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use barre_core::protocol::MessageId;
use gpui::{IntoElement, Pixels, ScrollHandle, Styled, canvas, point, px};

/// So long the clicked place is held, while the message arrives.
const HELD: Duration = Duration::from_millis(700);

#[derive(Default)]
pub struct Turn {
    /// The top of each folded line in the window.
    lines: Rc<RefCell<HashMap<MessageId, Pixels>>>,
    /// The message that was turned to, where its line was, and when.
    to: Option<(MessageId, Pixels, Instant)>,
    /// So many older messages stand behind "older messages" for this visit.
    pub folded: Cell<Option<usize>>,
    /// The message that the conversation was opened at.
    pub arrived: u64,
}

impl Turn {
    pub fn click(&mut self, id: MessageId) {
        let top = self.lines.borrow().get(&id).copied();
        self.to = top.map(|top| (id, top, Instant::now()));
    }

    /// Whether `open` was reached by a click on its line.
    pub fn to(&self, open: Option<MessageId>) -> bool {
        self.to.is_some_and(|(id, ..)| Some(id) == open)
    }

    pub fn start_over(&mut self, arrived: Option<MessageId>) {
        self.lines.borrow_mut().clear();
        self.to = None;
        self.folded.set(None);
        self.arrived = arrived.map_or(0, |id| id.0 as u64);
    }

    /// Lies over a folded line and notes where it is.
    pub fn note(&self, id: MessageId) -> impl IntoElement + use<> {
        let lines = self.lines.clone();
        canvas(
            move |bounds, _, _| {
                lines.borrow_mut().insert(id, bounds.top());
            },
            |_, (), _, _| (),
        )
        .absolute()
        .size_full()
    }

    /// Lies over the head of the open message and scrolls it to where its line
    /// was.
    pub fn hold(&self, scroll: &ScrollHandle) -> impl IntoElement + use<> {
        let scroll = scroll.clone();
        let held = self.to.filter(|(.., since)| since.elapsed() < HELD);
        canvas(
            move |bounds, window, _| {
                let Some((_, top, _)) = held else {
                    return;
                };
                let off = bounds.top() - top;
                if off.abs() > px(0.5) {
                    let at = scroll.offset();
                    scroll.set_offset(point(at.x, (at.y - off).min(px(0.0))));
                    window.on_next_frame(|window, _| window.refresh());
                }
            },
            |_, (), _, _| (),
        )
        .absolute()
        .size_full()
    }
}
