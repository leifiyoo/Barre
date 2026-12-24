//! Whether the frame of the window can be glass.
//!
//! The material is Mica of Windows 11. The window manager blurs the wallpaper once
//! and lays it behind the window, so it costs Barre nothing for each frame.

use barre_core::protocol::Settings;
use barre_platform::contrast::contrast_colors;
use gpui::WindowAppearance;

use super::Mode;

/// The first Windows that draws the material when a program asks for it.
const FIRST_BUILD: u32 = 22_621;

/// Windows makes the material light or dark like the system. With another theme
/// in Barre the words on it would be hard to read.
pub fn has_glass(settings: &Settings, mode: Mode, system: WindowAppearance) -> bool {
    let dark = matches!(
        system,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    );
    settings.glass
        && dark == (mode == Mode::Dark)
        && contrast_colors().is_none()
        && build().is_some_and(|build| build >= FIRST_BUILD)
}

#[cfg(windows)]
fn build() -> Option<u32> {
    let key = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion";
    let key = windows_registry::LOCAL_MACHINE.open(key).ok()?;
    key.get_string("CurrentBuildNumber").ok()?.parse().ok()
}

#[cfg(not(windows))]
fn build() -> Option<u32> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glass_needs_the_theme_of_the_system_and_the_setting() {
        let settings = Settings::default();
        let light = WindowAppearance::Light;
        assert!(!has_glass(&settings, Mode::Dark, light));
        let off = Settings {
            glass: false,
            ..settings
        };
        assert!(!has_glass(&off, Mode::Light, light));
    }
}
