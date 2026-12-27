//! How many panes fit the window.

use gpui::{App, Pixels, Window, px};

use crate::theme::ActiveLook;

/// The sidebar with icons alone. On macOS the three buttons of the window fit in.
const RAIL: f32 = if cfg!(target_os = "macos") {
    84.0
} else {
    60.0
};
/// The sidebar with icons and names.
const SIDEBAR: f32 = 208.0;
/// From this width on the names have room.
const WITH_NAMES: f32 = 1100.0;
/// The list beside a mail.
const LIST: f32 = 360.0;
/// How narrow and how wide the user can drag it.
const LIST_RANGE: (f32, f32) = (280.0, 560.0);
/// What the reader needs beside a dragged list.
const LEAST_READER: f32 = 400.0;
/// The room around the sheet that the mail lies on.
pub const GAP: f32 = 8.0;
/// The corners that Windows 11 draws around a window.
const WINDOW_ROUND: f32 = 8.0;

/// The corners of the sheet follow those of the window. A maximized window has
/// none, and the sheet keeps them.
pub fn sheet_round() -> Pixels {
    crate::theme::concentric(WINDOW_ROUND, GAP)
}
/// macOS lays the buttons of the window over the app, in the top left.
const LIGHTS: f32 = if cfg!(target_os = "macos") { 32.0 } else { 0.0 };

/// The room those buttons need. Fullscreen hides them.
pub fn lights(window: &Window) -> Pixels {
    match window.is_fullscreen() {
        true => px(0.0),
        false => px(LIGHTS),
    }
}

/// The line above the list and the message.
pub const BAR: f32 = 56.0;
/// Sender, address and the whole date side by side.
const WIDE_READER: f32 = 480.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panes {
    /// List and reader.
    Two,
    /// List and reader take turns.
    One,
}

/// Larger text needs more room, as if the window were smaller.
pub fn panes(window: &Window, cx: &App) -> Panes {
    panes_for(crate::frame::width(window).as_f32() / growth(cx))
}

/// Whether the reader has room for more than what is needed.
pub fn reader_is_wide(window: &Window, cx: &App) -> bool {
    let width = crate::frame::width(window).as_f32() / growth(cx);
    reader_width(width, list_in(width, cx.look().list)) >= WIDE_READER
}

/// Beside an open mail. Without one, the list has the whole window.
pub fn list_width(window: &Window, cx: &App) -> Pixels {
    let width = crate::frame::width(window).as_f32() / growth(cx);
    px((list_in(width, cx.look().list) * growth(cx)).round())
}

/// What a saved width stands for.
pub fn chosen_list(saved: u16) -> f32 {
    match saved {
        0 => LIST,
        saved => f32::from(saved).clamp(LIST_RANGE.0, LIST_RANGE.1),
    }
}

/// The width to save, if the divider is let go at `at` pixels of the window.
pub fn dragged_list(at: Pixels, window: &Window, cx: &App) -> u16 {
    let width = crate::frame::width(window).as_f32() / growth(cx);
    let at = at.as_f32() / growth(cx) - sidebar_for(width);
    let kept = list_in(width, at.clamp(LIST_RANGE.0, LIST_RANGE.1));
    // It is between the bounds above, so it fits.
    kept.round() as u16
}

/// A wide list gives way to the reader, down to the usual width.
fn list_in(width: f32, chosen: f32) -> f32 {
    let most = width - sidebar_for(width) - GAP - LEAST_READER;
    chosen.min(most.max(LIST))
}

/// Whether the sidebar shows names beside its icons.
pub fn has_names(window: &Window, cx: &App) -> bool {
    crate::frame::width(window).as_f32() / growth(cx) >= WITH_NAMES
}

pub fn sidebar_width(window: &Window, cx: &App) -> Pixels {
    cx.look().size(sidebar_for(
        crate::frame::width(window).as_f32() / growth(cx),
    ))
}

fn sidebar_for(width: f32) -> f32 {
    if width >= WITH_NAMES { SIDEBAR } else { RAIL }
}

/// Smaller text leaves the panes as they are.
fn growth(cx: &App) -> f32 {
    cx.look().scale().max(1.0)
}

/// For text of the normal size.
fn panes_for(width: f32) -> Panes {
    if width >= 760.0 {
        Panes::Two
    } else {
        Panes::One
    }
}

fn reader_width(width: f32, list: f32) -> f32 {
    match panes_for(width) {
        Panes::Two => width - sidebar_for(width) - list - GAP,
        Panes::One => width - 2.0 * GAP,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panes_follow_the_window_width() {
        assert_eq!(panes_for(760.0), Panes::Two);
        assert_eq!(panes_for(759.0), Panes::One);
    }

    #[test]
    fn the_reader_is_wider_alone_than_beside_a_list() {
        assert!(reader_width(1200.0, LIST) >= WIDE_READER);
        assert!(reader_width(860.0, LIST) < WIDE_READER);
        assert!(reader_width(760.0, LIST) < WIDE_READER);
        assert!(reader_width(740.0, LIST) >= WIDE_READER);
        assert!(reader_width(480.0, LIST) < WIDE_READER);
    }

    #[test]
    fn a_dragged_list_stays_in_its_bounds() {
        assert_eq!(chosen_list(0), LIST);
        assert_eq!(chosen_list(100), LIST_RANGE.0);
        assert_eq!(chosen_list(9000), LIST_RANGE.1);
        // Room for the reader, but never less than usual.
        assert_eq!(list_in(1600.0, 560.0), 560.0);
        assert_eq!(list_in(1000.0, 560.0), 1000.0 - RAIL - GAP - LEAST_READER);
        assert_eq!(list_in(760.0, 560.0), LIST);
    }
}
