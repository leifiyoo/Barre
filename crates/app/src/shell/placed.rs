//! Writes down where the window is.

use std::path::PathBuf;
use std::time::Duration;

use barre_platform::window::is_minimized;
use gpui::{AppContext, Context, Subscription, Task, Window};

use super::Shell;
use super::background::handle;
use crate::window_place::{self, Place};

/// A window that is dragged moves many times a second.
const SETTLED: Duration = Duration::from_millis(500);

pub struct Placed {
    file: PathBuf,
    place: Option<Place>,
    /// Writes once the window rests.
    write: Option<Task<()>>,
    _moves: Subscription,
}

impl Shell {
    pub fn remember_place(&mut self, file: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        self.placed = Some(Placed {
            file,
            place: None,
            write: None,
            _moves: cx.observe_window_bounds(window, Self::note_place),
        });
    }

    fn note_place(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // A window that was never shown, or is minimized, does not know its place.
        let hidden = self.background.away;
        if hidden || handle(window).is_some_and(is_minimized) {
            return;
        }
        let Some(placed) = &mut self.placed else {
            return;
        };
        let mut place = Place::of(window.window_bounds());
        if cfg!(target_os = "macos") && !window.is_fullscreen() {
            // There the bounds have the title bar in them, and the next window would get
            // another one on top: it would grow with every start.
            place.bounds.size = window.viewport_size();
        }
        placed.place = Some(place);
        let file = placed.file.clone();
        placed.write = Some(cx.spawn(async move |_, cx| {
            cx.background_executor().timer(SETTLED).await;
            cx.background_spawn(async move { save(&file, place) }).await;
        }));
    }

    /// Writes at once, because Barre is about to end.
    pub(super) fn save_place(&mut self) {
        if let Some(placed) = &mut self.placed
            && placed.write.take().is_some()
            && let Some(place) = placed.place
        {
            save(&placed.file, place);
        }
    }
}

fn save(file: &std::path::Path, place: Place) {
    if window_place::write(file, place).is_err() {
        barre_core::log::note("Windows did not keep the place of the window");
    }
}
