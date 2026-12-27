//! The message that is answered. It goes along with the mail, but nobody wants to
//! read it again while writing.

use barre_i18n::t;
use gpui::{App, Context, InteractiveElement, IntoElement, ParentElement, Styled, Window, px};
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::{Icon, Sizable, h_flex};

use super::Composer;
use crate::theme::{ActiveLook, IconName};

/// Takes the original from the end of the text. Only what Barre put there itself is
/// left out: a link can bring text that looks like an original, and nobody may send
/// that without seeing it.
pub(super) fn split<'a>(text: &'a str, original: &str) -> Option<&'a str> {
    text.strip_suffix(original).filter(|_| !original.is_empty())
}

impl Composer {
    #[cfg(test)]
    pub fn shown_text(&self, cx: &App) -> String {
        self.text.read(cx).value().to_string()
    }

    /// All that will be sent.
    pub(super) fn whole_text(&self, cx: &App) -> String {
        format!("{}{}", self.text.read(cx).value(), self.start.original)
    }

    /// The original can be changed like everything else once it is shown.
    pub(super) fn original_button(
        &self,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        if self.start.original.is_empty() {
            return None;
        }
        let look = *cx.look();
        Some(
            h_flex()
                .w_full()
                .flex_none()
                .debug_selector(|| "original".into())
                .child(
                    Button::new("original")
                        .ghost()
                        .small()
                        .icon(Icon::new(IconName::More))
                        .label(t("Show original message"))
                        .text_color(look.ink_secondary)
                        .ml(px(-8.0))
                        .on_click(
                            cx.listener(|this, _, window, cx| this.show_original(window, cx)),
                        ),
                ),
        )
    }

    fn show_original(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.whole_text(cx);
        self.start.original.clear();
        self.text.update(cx, |field, cx| {
            field.set_value(text, window, cx);
            field.focus(window, cx);
        });
        self.last = self.text.read(cx).value();
        self.show_marks(cx);
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::composer::tests::composer;
    use crate::demo::DemoState;
    use crate::reader::tests::{click, open_row};
    use crate::shell::tests::open;

    #[test]
    fn only_a_known_original_at_the_end_is_left_out() {
        let text = "Yes\n\nOn Monday, Mia wrote:\n> Hi";
        assert_eq!(split(text, "\n\nOn Monday, Mia wrote:\n> Hi"), Some("Yes"));
        assert_eq!(split(text, ""), None);
        assert_eq!(split(text, "\n\nAnother"), None);
    }

    #[gpui::test]
    fn the_original_is_sent_whether_it_is_shown_or_not(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        open_row(&shell, cx, |row| row.subject == "Train tickets");
        cx.simulate_keystrokes("r");
        cx.simulate_input("Aisle");
        let composer = composer(&shell, cx).unwrap();
        let read = |cx: &gpui::VisualTestContext| {
            composer.read_with(cx, |composer, cx| {
                let shown = composer.text.read(cx).value().to_string();
                (shown, composer.whole_text(cx))
            })
        };
        let (shown, whole) = read(cx);
        assert!(
            shown.starts_with("Aisle") && !shown.contains("wrote:"),
            "{shown}"
        );
        assert!(whole.contains(" wrote:\n> The tickets"), "{whole}");
        click("original", cx);
        assert_eq!(read(cx), (whole.clone(), whole));
        assert!(cx.debug_bounds("original").is_none());
    }

    #[gpui::test]
    fn an_answer_is_written_below_its_message(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        cx.simulate_resize(gpui::size(px(1200.0), px(800.0)));
        open_row(&shell, cx, |row| row.subject == "Train tickets");
        click("reply", cx);
        cx.simulate_input("Aisle");
        let card = cx.debug_bounds("answer-card").unwrap();
        assert!(card.size.height < px(320.0), "{card:?}");
        assert!(cx.debug_bounds("reply").is_none());
        let writing = composer(&shell, cx).unwrap();
        writing.update(cx, |_, cx| cx.emit(crate::composer::ComposerEvent::Grown));
        cx.run_until_parked();
        assert!(cx.debug_bounds("answer-card").is_none());
        // The same mail, only with more room.
        cx.simulate_input("!");
        let text = writing.read_with(cx, |composer, cx| composer.text.read(cx).value());
        assert!(text.starts_with("Aisle!"), "{text}");
    }

    #[gpui::test]
    fn a_low_window_has_no_room_for_both(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        cx.simulate_resize(gpui::size(px(1200.0), px(480.0)));
        open_row(&shell, cx, |row| row.subject == "Train tickets");
        cx.simulate_keystrokes("r");
        cx.run_until_parked();
        assert!(composer(&shell, cx).is_some());
        assert!(cx.debug_bounds("answer-card").is_none());
    }
}
