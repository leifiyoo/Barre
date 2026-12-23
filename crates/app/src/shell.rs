//! The main window: sidebar, message list and reader side by side.

use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, px, rgb};

use crate::args::ThemeChoice;
use crate::layout::{Panes, panes_for};
use crate::theme::{Mode, palette};

const SIDEBAR_WIDTH: f32 = 220.0;
const LIST_WIDTH: f32 = 360.0;

pub struct Shell {
    theme: ThemeChoice,
}

impl Shell {
    pub fn new(theme: ThemeChoice, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_appearance(window, |_, _, cx| cx.notify())
            .detach();
        Self { theme }
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let colors = palette(self.theme.resolve(window.appearance()));
        let panes = panes_for(window.viewport_size().width.as_f32());

        let list = div().h_full().bg(rgb(colors.canvas));
        let list = if panes == Panes::One {
            list.flex_1()
        } else {
            list.w(px(LIST_WIDTH)).flex_none()
        };

        let mut row = div().size_full().flex().bg(rgb(colors.canvas));
        if panes == Panes::Three {
            row = row.child(
                div()
                    .h_full()
                    .w(px(SIDEBAR_WIDTH))
                    .flex_none()
                    .bg(rgb(colors.sidebar)),
            );
        }
        row = row.child(list);
        if panes != Panes::One {
            row = row.child(
                div()
                    .h_full()
                    .flex_1()
                    .border_l_1()
                    .border_color(rgb(colors.hairline))
                    .bg(rgb(colors.canvas)),
            );
        }
        row
    }
}

impl ThemeChoice {
    /// `System` follows Windows, the other two are fixed.
    fn resolve(self, appearance: gpui::WindowAppearance) -> Mode {
        use gpui::WindowAppearance::{Dark, VibrantDark};
        match self {
            Self::Light => Mode::Light,
            Self::Dark => Mode::Dark,
            Self::System if matches!(appearance, Dark | VibrantDark) => Mode::Dark,
            Self::System => Mode::Light,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::WindowAppearance;

    #[test]
    fn only_the_system_choice_follows_windows() {
        for (choice, light, dark) in [
            (ThemeChoice::System, Mode::Light, Mode::Dark),
            (ThemeChoice::Light, Mode::Light, Mode::Light),
            (ThemeChoice::Dark, Mode::Dark, Mode::Dark),
        ] {
            assert_eq!(choice.resolve(WindowAppearance::Light), light);
            assert_eq!(choice.resolve(WindowAppearance::Dark), dark);
        }
    }
}
