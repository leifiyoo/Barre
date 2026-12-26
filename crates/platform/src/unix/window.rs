//! Hiding a window needs an icon to bring it back, and there is none yet.

pub fn hide_window(_window: isize) {}

pub fn show_window(_window: isize) {}

/// Not possible here.
pub fn cloak(_window: isize, _cloaked: bool) -> bool {
    false
}

pub fn is_minimized(_window: isize) -> bool {
    false
}
