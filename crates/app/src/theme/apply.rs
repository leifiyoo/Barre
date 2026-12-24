use barre_core::protocol::{Density, MotionChoice, Settings, TextSize, ThemeChoice};
use barre_platform::contrast::contrast_colors;
use gpui::{App, Global, Hsla, Pixels, WindowAppearance, px, rgb};
use gpui_component::{Theme, ThemeMode};

use super::{Mode, Palette, contrast_palette, fonts, palette};

/// The look of our own views: colors, text sizes and row heights.
#[derive(Debug, Clone, Copy)]
pub struct Look {
    pub canvas: Hsla,
    pub frame: Hsla,
    pub hover: Hsla,
    pub selected: Hsla,
    pub hairline: Hsla,
    pub ink: Hsla,
    pub ink_secondary: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla,
    pub link: Hsla,
    pub danger: Hsla,
    pub negative: Hsla,
    pub density: Density,
    /// The user's text size times that of Windows.
    scale: f32,
}

impl Global for Look {}

impl Look {
    pub fn new(colors: Palette, settings: &Settings, system_scale: f32) -> Self {
        let hsla = |color: u32| Hsla::from(rgb(color));
        let own = match settings.text_size {
            TextSize::Small => 0.92,
            TextSize::Normal => 1.0,
            TextSize::Large => 1.15,
            TextSize::Largest => 1.3,
        };
        Self {
            canvas: hsla(colors.canvas),
            frame: hsla(colors.frame),
            hover: hsla(colors.hover),
            selected: hsla(colors.selected),
            hairline: hsla(colors.hairline),
            ink: hsla(colors.ink),
            ink_secondary: hsla(colors.ink_secondary),
            accent: hsla(colors.accent),
            on_accent: hsla(colors.on_accent),
            link: hsla(colors.link),
            danger: hsla(colors.danger),
            negative: hsla(colors.negative),
            density: settings.density,
            // Beyond this the smallest window has no room for the list.
            scale: (own * system_scale).clamp(0.8, 1.6),
        }
    }

    /// A size that grows with the text, such as a font size or a row height.
    pub fn size(&self, normal: f32) -> Pixels {
        px((normal * self.scale).round())
    }

    /// How much larger text is than normal.
    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// Lists and the sidebar.
    pub fn text(&self) -> Pixels {
        self.size(13.0)
    }

    /// Times, counts and other words beside the main ones.
    pub fn text_small(&self) -> Pixels {
        self.size(12.0)
    }

    /// The body of a message.
    pub fn text_body(&self) -> Pixels {
        self.size(14.0)
    }

    /// The subject above a message.
    pub fn text_title(&self) -> Pixels {
        self.size(24.0)
    }
}

/// Reads the current look.
pub trait ActiveLook {
    fn look(&self) -> &Look;
}

impl ActiveLook for App {
    fn look(&self) -> &Look {
        self.global::<Look>()
    }
}

/// `System` follows Windows, the other two are fixed.
pub fn resolve(choice: ThemeChoice, appearance: WindowAppearance) -> Mode {
    use WindowAppearance::{Dark, VibrantDark};
    match choice {
        ThemeChoice::Light => Mode::Light,
        ThemeChoice::Dark => Mode::Dark,
        ThemeChoice::System if matches!(appearance, Dark | VibrantDark) => Mode::Dark,
        ThemeChoice::System => Mode::Light,
    }
}

/// Puts our tokens into every component and makes them the current `Look`.
pub fn apply(mode: Mode, settings: &Settings, system_scale: f32, cx: &mut App) {
    // Whoever chose a contrast theme in Windows needs it here too, whatever the
    // setting of Barre says.
    let (mode, colors) = match contrast_colors().map(contrast_palette) {
        Some(colors) => (colors.mode(), colors),
        None => (mode, palette(mode)),
    };
    let look = Look::new(colors, settings, system_scale);
    cx.set_global(look);
    let preference = match settings.reduce_motion {
        MotionChoice::System => gpui_base::ReduceMotionPreference::System,
        MotionChoice::Reduced => gpui_base::ReduceMotionPreference::Reduce,
        MotionChoice::Full => gpui_base::ReduceMotionPreference::Allow,
    };
    gpui_base::set_reduce_motion_preference(preference, cx);
    // Changing the mode loads that mode's stock colors, so ours come second.
    Theme::update(cx, |theme| {
        theme.mode = match mode {
            Mode::Light => ThemeMode::Light,
            Mode::Dark => ThemeMode::Dark,
        };
    });
    Theme::update(cx, |theme| paint(theme, &look));
}

fn paint(theme: &mut Theme, look: &Look) {
    theme.font_family = fonts::FAMILY.into();
    // Components size their text and padding from this one.
    theme.font_size = look.size(16.0);
    theme.radius = px(8.0);
    theme.radius_lg = px(16.0);
    theme.shadow = false;

    let clear = look.canvas.opacity(0.0);
    let colors = &mut theme.colors;
    colors.background = look.canvas;
    colors.foreground = look.ink;
    colors.border = look.hairline;
    colors.input = look.hairline;
    colors.caret = look.accent;
    colors.ring = look.accent;
    colors.selection = look.accent.opacity(0.25);
    colors.link = look.link;
    colors.link_hover = look.link;
    colors.link_active = look.link;
    colors.muted = look.hover;
    colors.muted_foreground = look.ink_secondary;
    colors.accent = look.selected;
    colors.accent_foreground = look.ink;
    colors.popover = look.canvas;
    colors.popover_foreground = look.ink;
    colors.group_box = look.hover;
    colors.group_box_foreground = look.ink;
    colors.skeleton = look.selected;
    colors.progress_bar = look.accent;
    colors.overlay = gpui::black().opacity(0.3);

    for (rest, hover, active) in [
        (
            &mut colors.primary,
            &mut colors.primary_hover,
            &mut colors.primary_active,
        ),
        (
            &mut colors.button_primary,
            &mut colors.button_primary_hover,
            &mut colors.button_primary_active,
        ),
    ] {
        *rest = look.accent;
        *hover = look.accent.opacity(0.9);
        *active = look.accent.opacity(0.8);
    }
    // A tint, so that the same button works on the window, a sheet and a notice.
    colors.button = look.ink.opacity(0.06);
    colors.button_hover = look.ink.opacity(0.09);
    colors.button_active = look.ink.opacity(0.12);
    colors.button_foreground = look.ink;
    colors.primary_foreground = look.on_accent;
    colors.button_primary_foreground = look.on_accent;
    for (rest, hover, active) in [
        (
            &mut colors.secondary,
            &mut colors.secondary_hover,
            &mut colors.secondary_active,
        ),
        (
            &mut colors.button_secondary,
            &mut colors.button_secondary_hover,
            &mut colors.button_secondary_active,
        ),
    ] {
        *rest = look.selected;
        *hover = look.selected.opacity(0.8);
        *active = look.selected.opacity(0.7);
    }
    colors.secondary_foreground = look.ink;
    colors.button_secondary_foreground = look.ink;
    for (rest, hover, active) in [
        (
            &mut colors.danger,
            &mut colors.danger_hover,
            &mut colors.danger_active,
        ),
        (
            &mut colors.button_danger,
            &mut colors.button_danger_hover,
            &mut colors.button_danger_active,
        ),
    ] {
        *rest = look.danger;
        *hover = look.danger.opacity(0.9);
        *active = look.danger.opacity(0.8);
    }
    colors.danger_foreground = look.on_accent;
    colors.button_danger_foreground = look.on_accent;

    colors.sidebar = look.canvas;
    colors.sidebar_foreground = look.ink;
    colors.sidebar_accent = look.selected;
    colors.sidebar_accent_foreground = look.ink;
    colors.sidebar_border = clear;
    colors.list = clear;
    colors.list_hover = look.hover;
    colors.list_active = look.selected;
    colors.list_active_border = clear;
    colors.switch = look.ink_secondary.opacity(0.45);
    colors.switch_thumb = gpui::white();
    colors.scrollbar = clear;
    colors.scrollbar_thumb = look.ink_secondary.opacity(0.4);
    colors.scrollbar_thumb_hover = look.ink_secondary.opacity(0.7);
    colors.title_bar = look.frame;
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestAppContext;
    use gpui_component::ActiveTheme;

    #[test]
    fn only_the_system_choice_follows_windows() {
        for (choice, light, dark) in [
            (ThemeChoice::System, Mode::Light, Mode::Dark),
            (ThemeChoice::Light, Mode::Light, Mode::Light),
            (ThemeChoice::Dark, Mode::Dark, Mode::Dark),
        ] {
            assert_eq!(resolve(choice, WindowAppearance::Light), light);
            assert_eq!(resolve(choice, WindowAppearance::Dark), dark);
        }
    }

    #[gpui::test]
    fn components_take_our_colors_in_both_modes(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_component::init(cx);
            for mode in [Mode::Dark, Mode::Light, Mode::Dark] {
                apply(mode, &Settings::default(), 1.0, cx);
                let colors = palette(mode);
                assert_eq!(cx.theme().background, rgb(colors.canvas).into());
                assert_eq!(cx.theme().foreground, rgb(colors.ink).into());
                assert_eq!(cx.theme().title_bar, rgb(colors.frame).into());
                assert_eq!(cx.theme().is_dark(), mode == Mode::Dark);
                // Red text on a red button cannot be read.
                let on_danger = rgb(colors.on_accent).into();
                assert_eq!(cx.theme().button_danger_foreground, on_danger);
                assert_eq!(cx.theme().font_family, fonts::FAMILY);
            }
        });
    }

    #[test]
    fn text_grows_with_the_setting_and_with_windows_up_to_a_limit() {
        let mut settings = Settings::default();
        let body = |settings: &Settings, system| {
            Look::new(palette(Mode::Light), settings, system)
                .text_body()
                .as_f32()
        };
        assert_eq!(body(&settings, 1.0), 14.0);
        settings.text_size = TextSize::Large;
        assert_eq!(body(&settings, 1.0), 16.0);
        assert_eq!(body(&settings, 1.2), 19.0);
        assert_eq!(body(&settings, 9.0), 22.0);
    }

    #[gpui::test]
    fn the_motion_setting_wins_over_the_system(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_component::init(cx);
            for (choice, reduced) in [(MotionChoice::Reduced, true), (MotionChoice::Full, false)] {
                let settings = Settings {
                    reduce_motion: choice,
                    ..Settings::default()
                };
                apply(Mode::Light, &settings, 1.0, cx);
                assert_eq!(cx.reduce_motion(), reduced);
            }
        });
    }
}
