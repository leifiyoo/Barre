//! The look from `docs/design.md`: colors, type, icons.

mod apply;
pub mod fonts;
mod icons;
mod text_scale;

pub use apply::{ActiveLook, Look, apply, resolve};
pub use icons::{Assets, IconName};
pub use text_scale::system_text_scale;

/// Light or dark, after the system setting has been resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Light,
    Dark,
}

/// One color per role, as `0xRRGGBB`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub canvas: u32,
    pub sidebar: u32,
    pub selected: u32,
    pub hairline: u32,
    pub ink: u32,
    pub ink_secondary: u32,
    pub accent: u32,
    pub on_accent: u32,
    pub negative: u32,
}

pub const fn palette(mode: Mode) -> Palette {
    match mode {
        Mode::Light => Palette {
            canvas: 0xFFFFFF,
            sidebar: 0xF5F5F5,
            selected: 0xEBEBEB,
            hairline: 0xF0F0F0,
            ink: 0x121212,
            ink_secondary: 0x666666,
            accent: 0x0A6CD6,
            on_accent: 0xFFFFFF,
            negative: 0xD6182E,
        },
        Mode::Dark => Palette {
            canvas: 0x0A0A0A,
            sidebar: 0x141414,
            selected: 0x262626,
            hairline: 0x222222,
            ink: 0xFAFAFA,
            ink_secondary: 0xA3A3A3,
            accent: 0x4C9BF0,
            on_accent: 0x0A0A0A,
            negative: 0xFF5266,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WCAG 2 contrast ratio.
    fn contrast(a: u32, b: u32) -> f64 {
        let luminance = |color: u32| {
            let channel = |shift: u32| {
                let value = f64::from((color >> shift) & 0xFF) / 255.0;
                if value <= 0.04045 {
                    value / 12.92
                } else {
                    ((value + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
        };
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn contrast_matches_the_wcag_examples() {
        assert!((contrast(0x000000, 0xFFFFFF) - 21.0).abs() < 0.01);
        assert!((contrast(0x777777, 0xFFFFFF) - 4.48).abs() < 0.01);
    }

    #[test]
    fn text_is_readable_in_both_modes() {
        for p in [palette(Mode::Light), palette(Mode::Dark)] {
            for bg in [p.canvas, p.sidebar, p.selected] {
                assert!(contrast(p.ink, bg) >= 4.5);
                assert!(contrast(p.ink_secondary, bg) >= 4.5);
                assert!(contrast(p.accent, bg) >= 3.0);
            }
            assert!(contrast(p.on_accent, p.accent) >= 4.5);
            assert!(contrast(p.on_accent, p.negative) >= 4.5);
        }
    }
}
