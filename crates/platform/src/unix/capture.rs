//! Linux has no way to keep a window out of screenshots, and macOS needs more
//! than Barre does yet.

/// Always false: the window stays visible to screenshots.
pub fn hide_from_capture(_window: isize, _hidden: bool) -> bool {
    false
}
