//! Marks the text of a drawn page. The page is a picture, so it tells the window
//! which letters lie between the two ends of the selection. The window does the rest:
//! it follows the pointer, scrolls along and copies with Ctrl C.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use barre_core::mime::{PageLine, Place};
use gpui::{
    App, Bounds, CursorStyle, Hitbox, MouseButton, MouseDownEvent, Pixels, Point, SharedString,
    Subscription, Window, fill, point, px, size,
};
use gpui_base::{
    TextSelectionCoverage, TextSelectionEndpoint, TextSelectionHandle, TextSelectionRegistration,
};

use super::find::{self, TINT_HERE};
use super::marked::{self, Marked};
use crate::theme::ActiveLook;

/// Strong enough on white and on the colors of a newsletter.
const TINT: f32 = 0.28;

#[derive(Clone)]
pub struct PageText {
    lines: Arc<[PageLine]>,
    /// The rendered glyphs, shared by accessibility and whole-message copy.
    pub words: SharedString,
    /// Where the lines lie. A long mail has too many letters to measure in every frame.
    extents: Rc<[Place]>,
    handle: TextSelectionHandle,
    marked: Rc<RefCell<Option<Marked>>>,
    /// What is marked and where it stands, kept for the same reason.
    tinted: Rc<RefCell<(Option<Marked>, Vec<Place>)>>,
    _changes: Rc<Subscription>,
    /// The whole mail is marked.
    whole: Rc<Cell<bool>>,
}

/// The places of the word that the user looks for.
pub struct Found {
    /// Each with whether it is the one that the user is at.
    pub places: Vec<(Place, bool)>,
    /// The mail still has to scroll there.
    pub jump: Rc<Cell<bool>>,
}

impl Found {
    /// Draws them and returns where the current one stands.
    pub fn paint(&self, frame: Frame, window: &mut Window, cx: &App) -> Option<Bounds<Pixels>> {
        let shown = window.content_mask().bounds;
        let accent = cx.look().accent;
        let mut at = None;
        for (place, here) in &self.places {
            let bounds = frame.to_window(place);
            let tint = if *here { TINT_HERE } else { find::TINT };
            if *here && at.is_none() {
                at = Some(bounds);
            }
            if bounds.intersects(&shown) {
                window.paint_quad(fill(bounds, accent.opacity(tint)));
            }
        }
        at
    }
}

/// Where a page lies in the window.
#[derive(Clone, Copy)]
pub struct Frame {
    pub bounds: Bounds<Pixels>,
    /// Pixels of the window for one unit of the page.
    pub zoom: f32,
}

impl Frame {
    fn to_page(self, spot: Point<Pixels>) -> (f32, f32) {
        let inside = spot - self.bounds.origin;
        (inside.x.as_f32() / self.zoom, inside.y.as_f32() / self.zoom)
    }

    fn to_window(self, place: &Place) -> Bounds<Pixels> {
        let part = |value: f32| px(value * self.zoom);
        Bounds {
            origin: self.bounds.origin + point(part(place.x), part(place.y)),
            size: size(part(place.width), part(place.height)),
        }
    }
}

impl PageText {
    pub fn new(
        lines: Arc<[PageLine]>,
        whole: Rc<Cell<bool>>,
        window: &Window,
        cx: &mut App,
    ) -> Self {
        let handle = TextSelectionHandle::new("", cx);
        let marked = Rc::new(RefCell::new(None::<Marked>));
        let (copied, text) = (marked.clone(), lines.clone());
        handle.copy_with(
            move |_| {
                let marked = copied.borrow().clone();
                marked.map_or_else(String::new, |marked| marked::text(&text, &marked))
            },
            cx,
        );
        let cleared = marked.clone();
        handle.clear_with(move |_| *cleared.borrow_mut() = None, cx);
        let changes = handle.refresh_window_on_change(window, cx);
        Self {
            words: marked::all(&lines)
                .map(|range| marked::text(&lines, &range))
                .unwrap_or_default()
                .into(),
            extents: lines.iter().map(marked::extent).collect(),
            lines,
            handle,
            marked,
            tinted: Rc::default(),
            _changes: Rc::new(changes),
            whole,
        }
    }

    pub fn is_of(&self, lines: &Arc<[PageLine]>) -> bool {
        Arc::ptr_eq(&self.lines, lines)
    }

    /// Takes part in the selection of the window and draws what is marked.
    pub fn paint(&self, frame: Frame, hitbox: &Hitbox, window: &mut Window, cx: &mut App) {
        let shown = window.content_mask().bounds;
        let lines = self.extents.iter().map(|place| frame.to_window(place));
        let lines: Vec<_> = lines.filter(|bounds| bounds.intersects(&shown)).collect();
        if lines
            .iter()
            .any(|line| line.contains(&window.mouse_position()))
        {
            window.set_cursor_style(CursorStyle::IBeam, hitbox);
        }
        let registration = TextSelectionRegistration::new(hitbox.clone(), frame.bounds)
            .in_paint_order()
            .with_text_bounds(lines)
            .with_rendered_element(&self.handle, window, cx);
        self.handle.register(registration, window, cx);
        // Two clicks on a word mark it here, and not the window.
        if !self.handle.has_local_selection(cx) {
            *self.marked.borrow_mut() = self.dragged(frame, cx);
        }
        if self.whole.get() {
            *self.marked.borrow_mut() = marked::all(&self.lines);
        }
        let marked = self.marked.borrow();
        let mut tinted = self.tinted.borrow_mut();
        if tinted.0 != *marked {
            let places = marked
                .as_ref()
                .map(|marked| marked::places(&self.lines, marked));
            *tinted = (marked.clone(), places.unwrap_or_default());
        }
        let color = cx.look().accent.opacity(TINT);
        for place in &tinted.1 {
            let bounds = frame.to_window(place);
            if bounds.intersects(&shown) {
                window.paint_quad(fill(bounds, color));
            }
        }
        self.listen(frame, hitbox.clone(), window);
    }

    fn dragged(&self, frame: Frame, cx: &App) -> Option<Marked> {
        let snapshot = self.handle.snapshot(cx)?;
        let whole = marked::all(&self.lines)?;
        let me = self.handle.entity_id();
        let in_window = snapshot.window_points();
        let spot = |end: TextSelectionEndpoint, at: Option<Point<Pixels>>| {
            let at = match end.entity_id() {
                Some(id) if id == me => frame.bounds.origin + end.content_point(),
                _ => at?,
            };
            let (x, y) = frame.to_page(at);
            marked::closest(&self.lines, x, y)
        };
        let anchor = snapshot.anchor();
        let cursor = snapshot.cursor();
        let from = || spot(anchor, in_window.map(|points| points.anchor()));
        let to = || spot(cursor, in_window.map(|points| points.cursor()));
        // The end that lies on this page.
        let own = || match anchor.entity_id() {
            Some(id) if id == me => from(),
            _ => to(),
        };
        let (from, to) = match snapshot.coverage() {
            TextSelectionCoverage::Bounded => (from()?, to()?),
            TextSelectionCoverage::FromStart => (whole.start, own()?),
            TextSelectionCoverage::ToEnd => (own()?, whole.end),
            TextSelectionCoverage::Full => (whole.start, whole.end),
        };
        (from != to).then(|| from.min(to)..from.max(to))
    }

    fn listen(&self, frame: Frame, hitbox: Hitbox, window: &mut Window) {
        let this = self.clone();
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            let is_mine = phase.bubble()
                && event.button == MouseButton::Left
                && event.click_count > 1
                && hitbox.is_hovered(window);
            if !is_mine {
                return;
            }
            let (x, y) = frame.to_page(event.position);
            let marked = match event.click_count {
                2 => marked::word(&this.lines, x, y),
                _ => marked::paragraph(&this.lines, x, y),
            };
            this.handle.set_local_selection(marked.is_some(), cx);
            *this.marked.borrow_mut() = marked;
            window.refresh();
        });
    }
}
