//! The look from `docs/design.md`: colors, type, icons.

mod apply;
pub mod fonts;
mod glass;
mod icons;
mod text_scale;

use barre_platform::contrast::ContrastColors;

pub use apply::{ActiveLook, Look, apply, night, resolve};
pub use glass::has_glass;
pub use icons::{Assets, IconName};
pub use text_scale::system_text_scale;

/// The corners of something that lies `padding` inside of a shape with the corners
/// `outer`. Only then is the space between the two edges the same all around.
pub fn concentric(outer: f32, padding: f32) -> gpui::Pixels {
    // Far inside, the corners have nothing to do with each other any more.
    gpui::px((outer - padding).max(6.0))
}

/// Light or dark, after the system setting has been resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Light,
    Dark,
}

/// One color per role, as `0xRRGGBB`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// The panel that holds everything.
    pub canvas: u32,
    /// Around the panel, with the title bar on it.
    pub frame: u32,
    /// Under the pointer, and the fill of quiet boxes.
    pub hover: u32,
    pub selected: u32,
    pub hairline: u32,
    /// Menus, dialogs and notices: lighter than the page below them in dark.
    pub raised: u32,
    pub ink: u32,
    pub ink_secondary: u32,
    /// Fills only. As text it is `link`.
    pub accent: u32,
    pub on_accent: u32,
    pub link: u32,
    /// Fills only. As text it is `negative`.
    pub danger: u32,
    pub negative: u32,
    /// The track of a switch that is on.
    pub on: u32,
}

impl Palette {
    /// Whether the text is lighter than what is behind it.
    fn mode(&self) -> Mode {
        let light = |color: u32| {
            color
                .to_be_bytes()
                .iter()
                .map(|&one| u32::from(one))
                .sum::<u32>()
        };
        match light(self.ink) > light(self.canvas) {
            true => Mode::Dark,
            false => Mode::Light,
        }
    }
}

pub const fn palette(mode: Mode) -> Palette {
    match mode {
        Mode::Light => Palette {
            canvas: 0xFFFFFF,
            frame: 0xF4F4F4,
            hover: 0xEDEDED,
            selected: 0xE6E6E6,
            hairline: 0xE6E6E6,
            raised: 0xFFFFFF,
            ink: 0x1B1B1B,
            ink_secondary: 0x5F5F5F,
            accent: 0x0074D0,
            on_accent: 0xFFFFFF,
            link: 0x0067B8,
            danger: 0xDC1F2E,
            negative: 0xCD0021,
            on: 0x34C759,
        },
        Mode::Dark => Palette {
            canvas: 0x171717,
            frame: 0x0C0C0C,
            hover: 0x1F1F1F,
            selected: 0x292929,
            hairline: 0x262626,
            raised: 0x272727,
            ink: 0xEEEEEE,
            ink_secondary: 0x9C9C9C,
            accent: 0x0074D0,
            on_accent: 0xFFFFFF,
            link: 0x3DA5F5,
            danger: 0xDC1F2E,
            negative: 0xFC5A5D,
            on: 0x30D158,
        },
    }
}

/// The colors of a contrast theme of Windows in our roles. Such a theme has few
/// colors, so gray text gets the full one, and lines can be seen.
pub fn contrast_palette(colors: ContrastColors) -> Palette {
    let ContrastColors { window, text, link } = colors;
    Palette {
        canvas: window,
        frame: window,
        hover: mix(window, text, 7),
        selected: mix(window, text, 12),
        hairline: text,
        raised: window,
        ink: text,
        ink_secondary: text,
        accent: link,
        on_accent: window,
        link,
        danger: text,
        negative: text,
        on: link,
    }
}

/// `percent` of the second color in the first.
fn mix(one: u32, other: u32, percent: u32) -> u32 {
    let channel = |shift: u32| {
        let part = |color: u32| (color >> shift) & 0xFF;
        ((part(one) * (100 - percent) + part(other) * percent) / 100) << shift
    };
    channel(16) | channel(8) | channel(0)
}

/// The blue of the app's icon, behind its mark.
pub fn brand() -> gpui::Hsla {
    gpui::rgb(0x0088ff).into()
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
            for bg in [p.canvas, p.frame, p.hover, p.selected, p.raised] {
                for text in [p.ink, p.ink_secondary, p.link, p.negative] {
                    assert!(contrast(text, bg) >= 4.5, "{text:06X} on {bg:06X}");
                }
                assert!(contrast(p.accent, bg) >= 3.0);
            }
            assert!(contrast(p.on_accent, p.accent) >= 4.5);
            assert!(contrast(p.on_accent, p.danger) >= 4.5);
        }
    }

    /// The four contrast themes that Windows 11 comes with.
    #[test]
    fn text_is_readable_in_the_contrast_themes() {
        for (window, text, link) in [
            (0x202020, 0xFFFFFF, 0x75E9FC),
            (0xFFFAEF, 0x3D3D3D, 0x1C5E75),
            (0x2D3236, 0xFFFFFF, 0x70EBDE),
            (0x000000, 0xFFFFFF, 0x8080FF),
        ] {
            let p = contrast_palette(ContrastColors { window, text, link });
            assert_eq!(p.mode() == Mode::Light, window == 0xFFFAEF);
            for bg in [p.canvas, p.frame, p.hover, p.selected] {
                assert!(contrast(p.ink, bg) >= 7.0);
                assert!(contrast(p.ink_secondary, bg) >= 7.0);
            }
            assert!(contrast(p.on_accent, p.accent) >= 4.5);
            assert!(contrast(p.on_accent, p.danger) >= 7.0);
            assert!(contrast(p.selected, p.canvas) > 1.2);
        }
    }
}
