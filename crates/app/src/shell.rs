//! The main window: sidebar, message list and reader side by side.

use gpui::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div, px, rgb,
};
use gpui_component::input::{Input, InputState};

use crate::args::ThemeChoice;
use crate::layout::{Panes, panes_for};
use crate::theme::{Mode, palette};

const SIDEBAR_WIDTH: f32 = 220.0;
const LIST_WIDTH: f32 = 360.0;

pub struct Shell {
    theme: ThemeChoice,
    search: Entity<InputState>,
}

impl Shell {
    pub fn new(theme: ThemeChoice, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_appearance(window, |_, _, cx| cx.notify())
            .detach();
        let search = cx.new(|cx| InputState::new(window, cx).placeholder("Search"));
        search.update(cx, |search, cx| search.focus(window, cx));
        Self { theme, search }
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let colors = palette(self.theme.resolve(window.appearance()));
        let panes = panes_for(window.viewport_size().width.as_f32());

        let list = div()
            .h_full()
            .p_3()
            .bg(rgb(colors.canvas))
            .child(Input::new(&self.search));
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
    use gpui::{EntityInputHandler, TestAppContext, WindowAppearance};
    use gpui_component::Root;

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

    /// An input method first shows a marked draft, then replaces it.
    #[gpui::test]
    fn search_takes_umlauts_and_input_methods(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let mut search = None;
        let (_, cx) = cx.add_window_view(|window, cx| {
            let shell = cx.new(|cx| Shell::new(ThemeChoice::Light, window, cx));
            search = Some(shell.read(cx).search.clone());
            Root::new(shell, window, cx)
        });
        let search = search.unwrap();
        cx.simulate_input("Grüße ");
        search.update_in(cx, |search, window, cx| {
            search.replace_and_mark_text_in_range(None, "にほ", None, window, cx);
            assert!(search.marked_text_range(window, cx).is_some());
            search.replace_text_in_range(None, "日本", window, cx);
            assert!(search.marked_text_range(window, cx).is_none());
        });
        search.read_with(cx, |search, _| assert_eq!(search.value(), "Grüße 日本"));
    }
}
