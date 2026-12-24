//! How many panes fit the window.

use gpui::{App, Pixels, Window, px};

use crate::theme::ActiveLook;

const LIST: f32 = 360.0;
/// The sidebar with its names, and with icons only.
const SIDEBAR: [f32; 2] = [220.0, 48.0];
/// Sender, address and the whole date side by side.
const WIDE_READER: f32 = 480.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panes {
    /// Sidebar, list and reader.
    Three,
    /// List and reader. The sidebar is collapsed.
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
    if width >= 1000.0 {
        Panes::Three
    } else if width >= 720.0 {
        Panes::Two
    } else {
        Panes::One
    }
}

fn reader_width(width: f32) -> f32 {
    match panes_for(width) {
        Panes::Three => width - LIST - SIDEBAR[0],
        Panes::Two => width - LIST - SIDEBAR[1],
        Panes::One => width,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panes_follow_the_window_width() {
        assert_eq!(panes_for(1000.0), Panes::Three);
        assert_eq!(panes_for(999.0), Panes::Two);
        assert_eq!(panes_for(720.0), Panes::Two);
        assert_eq!(panes_for(719.0), Panes::One);
    }

    #[test]
    fn the_reader_is_wider_alone_than_beside_a_list() {
        assert!(reader_width(1200.0) >= WIDE_READER);
        assert!(reader_width(1000.0) < WIDE_READER);
        assert!(reader_width(720.0) < WIDE_READER);
        assert!(reader_width(700.0) >= WIDE_READER);
    }
}
