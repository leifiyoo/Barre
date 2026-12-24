//! The message that is answered. It goes along with the mail, but nobody wants to
//! read it again while writing.

use gpui::{App, Context, InteractiveElement, IntoElement, ParentElement, Styled, Window, px};
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::{Icon, Sizable, h_flex};

use super::Composer;
use crate::theme::{ActiveLook, IconName};

/// Splits what was written from the original message below it. Both together are
/// the text again. Anything written below or between the quoted lines stays with the
/// text, because it must be seen.
pub(super) fn split(text: &str) -> (&str, &str) {
    let forwarded = text.match_indices("\n\nForwarded message\nFrom: ").next();
    let answered = text.match_indices("\n\nOn ").find(|(at, _)| {
        let rest = text.get(at + 2..).unwrap_or_default();
        let mut lines = rest.lines();
        lines.next().is_some_and(|line| line.ends_with(" wrote:"))
            && lines.next().is_some_and(|line| line.starts_with('>'))
            && lines.all(|line| line.starts_with('>'))
    });
    let at = match (forwarded, answered) {
        (Some((one, _)), Some((other, _))) => one.min(other),
        (Some((at, _)), None) | (None, Some((at, _))) => at,
        (None, None) => text.len(),
    };
    text.split_at_checked(at).unwrap_or((text, ""))
}

impl Composer {
    /// All that will be sent.
    pub(super) fn whole_text(&self, cx: &App) -> String {
        format!("{}{}", self.text.read(cx).value(), self.original)
    }

    /// The original can be changed like everything else once it is shown.
    pub(super) fn original_button(
        &self,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        if self.original.is_empty() {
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
                        .label("Show original message")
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
        self.original.clear();
        self.text.update(cx, |field, cx| {
            field.set_value(text, window, cx);
            field.focus(window, cx);
        });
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
    fn only_an_original_at_the_end_is_split_off() {
        for (text, original) in [
            (
                "Yes\n\nRobin",
                "\n\nOn Monday, Mia wrote:\n> Hi\n>\n>> On x wrote:",
            ),
            (
                "",
                "\n\nForwarded message\nFrom: a@x.com\nDate: x\n\nHi\n\nOn x, y wrote:\n> z",
            ),
            ("See below.\n\nOn Monday, Mia wrote:\n> Hi\nNo.\n> Bye", ""),
            ("On my way.\n\nOn Monday we meet.", ""),
            ("Grüße", ""),
        ] {
            let whole = format!("{text}{original}");
            assert_eq!(split(&whole), (text, original));
        }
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
