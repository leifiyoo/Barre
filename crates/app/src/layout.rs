//! How many panes fit the window.

use gpui::{App, Pixels, Window, px};

use crate::theme::ActiveLook;

/// The icons at the left edge.
pub const RAIL: f32 = 52.0;
const LIST: f32 = 328.0;
/// The room around the sheet that the mail lies on.
pub const GAP: f32 = 8.0;
/// The line above the list and the message.
pub const BAR: f32 = 52.0;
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
    panes_for(window.viewport_size().width.as_f32() / growth(cx))
}

/// Whether the reader has room for more than what is needed.
pub fn reader_is_wide(window: &Window, cx: &App) -> bool {
    reader_width(window.viewport_size().width.as_f32() / growth(cx)) >= WIDE_READER
}

pub fn list_width(cx: &App) -> Pixels {
    px((LIST * growth(cx)).round())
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

fn reader_width(width: f32) -> f32 {
    match panes_for(width) {
        Panes::Two => width - RAIL - LIST - GAP,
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
        assert!(reader_width(1200.0) >= WIDE_READER);
        assert!(reader_width(860.0) < WIDE_READER);
        assert!(reader_width(760.0) < WIDE_READER);
        assert!(reader_width(740.0) >= WIDE_READER);
        assert!(reader_width(480.0) < WIDE_READER);
    }
}
