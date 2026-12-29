use barre_core::protocol::{Density, MotionChoice, Settings, TextSize, ThemeChoice};
use barre_glass::{Fill, Material};
use barre_platform::contrast::contrast_colors;
use gpui::{App, BoxShadow, Global, Hsla, Pixels, WindowAppearance, px, rgb};
use gpui_component::{Theme, ThemeMode};

use super::{Mode, Palette, contrast_palette, fonts, glass, palette};

/// The look of our own views: colors, text sizes and row heights.
#[derive(Debug, Clone, Copy)]
pub struct Look {
    pub canvas: Hsla,
    pub frame: Hsla,
    pub hover: Hsla,
    pub selected: Hsla,
    pub hairline: Hsla,
    surface: Hsla,
    pub ink: Hsla,
    pub ink_secondary: Hsla,
    pub accent: Hsla,
    pub on_accent: Hsla,
    pub link: Hsla,
    pub danger: Hsla,
    pub negative: Hsla,
    pub on: Hsla,
    pub density: Density,
    /// The light of the website fills the window.
    pub night: bool,
    /// The width of the list beside a mail, before the text size.
    pub list: f32,
    /// Pixels of the screen to one of ours, if what floats is glass.
    pub glass: Option<f32>,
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
            surface: hsla(colors.raised),
            ink: hsla(colors.ink),
            ink_secondary: hsla(colors.ink_secondary),
            accent: hsla(colors.accent),
            on_accent: hsla(colors.on_accent),
            link: hsla(colors.link),
            danger: hsla(colors.danger),
            negative: hsla(colors.negative),
            on: hsla(colors.on),
            density: settings.density,
            night: false,
            list: crate::layout::chosen_list(settings.list_width),
            glass: None,
            // Beyond this the smallest window has no room for the list.
            scale: (own * system_scale).clamp(0.8, 1.6),
        }
    }

    /// A size that grows with the text, such as a font size or a row height.
    pub fn size(&self, normal: f32) -> Pixels {
        px((normal * self.scale).round())
    }

    /// The same look with larger or smaller text.
    pub fn zoomed(mut self, factor: f32) -> Self {
        self.scale *= factor;
        self
    }

    /// How much larger text is than normal.
    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// Lists and the sidebar.
    pub fn text(&self) -> Pixels {
        self.size(14.0)
    }

    /// Times, counts and other words beside the main ones.
    pub fn text_small(&self) -> Pixels {
        self.size(13.0)
    }

    /// The body of a message.
    pub fn text_body(&self) -> Pixels {
        self.size(15.0)
    }

    /// The subject above a message.
    pub fn text_title(&self) -> Pixels {
        self.size(28.0)
    }

    pub fn is_dark(&self) -> bool {
        self.ink.l > self.canvas.l
    }

    /// Behind a menu. Glass, so that the page shows through without its words being
    /// read. Without glass nothing could blur them, so it is opaque.
    pub fn menu(&self) -> Hsla {
        // Lifted: the recipe of a menu also where it is short.
        self.glass(Material::Regular, 1.0, 0.0)
            .unwrap_or(self.surface)
    }

    /// What pops up to be read and is not a menu: a list of choices, a notice.
    pub fn pane(&self) -> Hsla {
        self.surface
    }

    /// The line around what pops up.
    pub fn ring(&self) -> Hsla {
        match self.hairline == self.ink {
            true => self.ink,
            false => self.ink.opacity(if self.is_dark() { 0.12 } else { 0.08 }),
        }
    }

    /// The shadow that lifts it off the page.
    pub fn lift(&self) -> Vec<BoxShadow> {
        let shadow = |down: f32, blur: f32, ink: f32| {
            let dark = if self.is_dark() { 2.5 } else { 1.0 };
            BoxShadow::new(px(0.0), px(down), gpui::black().opacity(ink * dark))
                .blur_radius(px(blur))
        };
        let ring = BoxShadow::new(px(0.0), px(0.0), self.ring()).spread_radius(px(1.0));
        vec![ring, shadow(8.0, 16.0, 0.16), shadow(2.0, 4.0, 0.08)]
    }

    /// Glass for bars and buttons that float. `glow` goes from 0 to 1.
    pub fn lit_pane(&self, glow: f32) -> Hsla {
        self.glass(Material::Regular, 0.0, glow)
            .unwrap_or(self.canvas)
    }

    /// `None` where glass is off.
    pub fn glass(&self, material: Material, lift: f32, glow: f32) -> Option<Hsla> {
        let fill = Fill {
            material,
            dark: self.is_dark(),
            scale: self.glass?,
            lift,
            glow,
            tint: [0.0; 4],
        };
        Some(glass::paint(&fill))
    }

    /// The line around what floats. Glass has its own.
    pub fn pane_edge(&self) -> Hsla {
        match self.glass {
            Some(_) => self.hairline.opacity(0.0),
            None => self.hairline,
        }
    }

    /// Behind fields and tracks. A tint, so that it works on the window and a sheet.
    pub fn fill(&self) -> Hsla {
        // Stronger on the night, to stand out from the light behind it.
        self.ink.opacity(if self.night { 0.1 } else { 0.06 })
    }

    /// Below the thumb of a switch or a choice.
    pub fn track(&self) -> Hsla {
        let gray = Hsla::from(rgb(0x767680));
        gray.opacity(if self.is_dark() { 0.28 } else { 0.14 })
    }

    /// Around a field or a chosen part. Nothing, except in the contrast themes of
    /// Windows, where a tint is hard to see and lines have the color of text.
    pub fn edge(&self) -> Hsla {
        match self.hairline == self.ink {
            true => self.ink,
            false => self.ink.opacity(if self.night { 0.18 } else { 0.0 }),
        }
    }

    /// What lies on a fill.
    pub fn raised(&self) -> Hsla {
        match self.is_dark() {
            true => self.ink.opacity(0.14),
            false => self.canvas,
        }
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
pub fn apply(mode: Mode, settings: &Settings, system_scale: f32, glass: Option<f32>, cx: &mut App) {
    // Whoever chose a contrast theme in Windows needs it here too, whatever the
    // setting of Barre says.
    let (mode, colors) = match contrast_colors().map(contrast_palette) {
        Some(colors) => (colors.mode(), colors),
        None => (mode, palette(mode)),
    };
    let mut look = Look::new(colors, settings, system_scale);
    look.glass = glass;
    cx.set_global(look);
    let preference = match settings.reduce_motion {
        // The clock of a test stands still, and so would everything that moves.
        MotionChoice::System if cfg!(test) => gpui_base::ReduceMotionPreference::Reduce,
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

/// Lays the look of the night over the dark one, which has to be on: its gray
/// does not go with the light.
pub fn night(color: u32, cx: &mut App) {
    let mut look = *cx.global::<Look>();
    look.night = true;
    look.canvas = Hsla::from(rgb(color));
    look.frame = look.canvas;
    cx.set_global(look);
    Theme::update(cx, |theme| paint(theme, &look));
}

fn paint(theme: &mut Theme, look: &Look) {
    theme.font_family = fonts::FAMILY.into();
    // Components size their text and padding from this one.
    theme.font_size = look.size(16.0);
    theme.radius = px(12.0);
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
    // Behind the line of a menu, which is glass.
    colors.accent = look.ink.opacity(0.08);
    colors.accent_foreground = look.ink;
    colors.popover = look.menu();
    colors.popover_foreground = look.ink;
    colors.group_box = look.hover;
    colors.group_box_foreground = look.ink;
    colors.skeleton = look.selected;
    colors.progress_bar = look.accent;
    // Dark enough that a dialog stands apart from the page.
    colors.overlay = gpui::black().opacity(if look.is_dark() { 0.6 } else { 0.36 });

    // The main action is ink. Blue stays free for what is unread, links and focus.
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
        *rest = look.ink;
        *hover = look.ink.opacity(0.86);
        *active = look.ink.opacity(0.74);
    }
    // A tint, so that the same button works on the window, a sheet and a notice.
    colors.button = look.ink.opacity(0.06);
    colors.button_hover = look.ink.opacity(0.09);
    colors.button_active = look.ink.opacity(0.12);
    colors.button_foreground = look.ink;
    colors.primary_foreground = look.canvas;
    colors.button_primary_foreground = look.canvas;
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
    // The words of what deletes something in a menu. Red buttons have their own.
    colors.danger = look.negative;
    colors.danger_hover = look.negative.opacity(0.9);
    colors.danger_active = look.negative.opacity(0.8);
    colors.button_danger = look.danger;
    colors.button_danger_hover = look.danger.opacity(0.9);
    colors.button_danger_active = look.danger.opacity(0.8);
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
    // Seen on the gray track and on the one in ink.
    colors.switch_thumb = look.canvas;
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
                apply(mode, &Settings::default(), 1.0, None, cx);
                let colors = palette(mode);
                assert_eq!(cx.theme().background, rgb(colors.canvas).into());
                assert_eq!(cx.theme().foreground, rgb(colors.ink).into());
                assert_eq!(cx.theme().title_bar, rgb(colors.frame).into());
                assert_eq!(cx.theme().is_dark(), mode == Mode::Dark);
                // Red text on a red button cannot be read.
                let on_danger = rgb(colors.on_accent).into();
                assert_eq!(cx.theme().button_danger_foreground, on_danger);
                assert_eq!(cx.theme().font_family, fonts::FAMILY);
                // A knob in the color of its track cannot be seen.
                assert_ne!(cx.theme().switch_thumb, cx.theme().primary);
                assert_eq!(cx.look().edge().a, 0.0);
            }
        });
    }

    #[test]
    fn fields_have_an_outline_in_a_contrast_theme() {
        let colors = contrast_palette(barre_platform::contrast::ContrastColors {
            window: 0x000000,
            text: 0xFFFFFF,
            link: 0xFFFF00,
        });
        let look = Look::new(colors, &Settings::default(), 1.0);
        assert_eq!(look.edge(), look.ink);
    }

    #[test]
    fn text_grows_with_the_setting_and_with_windows_up_to_a_limit() {
        let mut settings = Settings::default();
        let body = |settings: &Settings, system| {
            Look::new(palette(Mode::Light), settings, system)
                .text_body()
                .as_f32()
        };
        assert_eq!(body(&settings, 1.0), 15.0);
        settings.text_size = TextSize::Large;
        assert_eq!(body(&settings, 1.0), 17.0);
        assert_eq!(body(&settings, 1.2), 21.0);
        assert_eq!(body(&settings, 9.0), 24.0);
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
                apply(Mode::Light, &settings, 1.0, None, cx);
                assert_eq!(cx.reduce_motion(), reduced);
            }
        });
    }

    #[gpui::test]
    fn menus_are_glass_where_there_is_glass_and_the_window_never(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_component::init(cx);
            let settings = Settings::default();
            for glass in [Some(1.5), None] {
                apply(Mode::Dark, &settings, 1.0, glass, cx);
                let read = |color: Hsla| Fill::read([color.h, color.s, color.l]);
                let menu = read(cx.theme().popover);
                assert_eq!(menu.map(|fill| fill.lift), glass.map(|_| 1.0));
                assert_eq!(read(cx.theme().background), None);
            }
        });
    }
}
