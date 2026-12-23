//! How many panes fit the window.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panes {
    /// Sidebar, list and reader.
    Three,
    /// List and reader. The sidebar is collapsed.
    Two,
    /// List and reader take turns.
    One,
}

/// Picks the panes for a window `width` in logical pixels.
pub fn panes_for(width: f32) -> Panes {
    if width >= 1000.0 {
        Panes::Three
    } else if width >= 720.0 {
        Panes::Two
    } else {
        Panes::One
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
}
