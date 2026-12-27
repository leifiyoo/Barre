//! Glass: menus, bars and the thumbs of switches bend what is behind them.
//!
//! It is a color like any other. Our copy of the renderer of GPUI knows it and paints
//! glass there, see `vendor/gpui_renderer_d3d11/CHANGES.md`.

use barre_core::protocol::Settings;
use barre_glass::Fill;
use barre_platform::contrast::contrast_colors;
use gpui::{Hsla, Window};

/// Whether this window paints glass. Without a graphics card the processor would have
/// to blur, and a contrast theme wants plain colors. A Mac always has one, and GPUI
/// does not say which there.
pub fn has_glass(settings: &Settings, window: &Window) -> bool {
    settings.glass
        && contrast_colors().is_none()
        && (cfg!(target_os = "macos")
            || window
                .gpu_specs()
                .is_some_and(|gpu| !gpu.is_software_emulated))
}

/// The color that the renderer paints as this glass.
pub fn paint(fill: &Fill) -> Hsla {
    let [h, s, l] = fill.mark();
    Hsla { h, s, l, a: 1.0 }
}
