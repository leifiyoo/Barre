//! The AI writes or changes the text. What it says is only shown until the user
//! takes it, and it never gets into a mail by itself.

use barre_core::protocol::{Asked, Command, Question, Ticket};
use gpui::{
    AnyElement, AppContext, BoxShadow, Context, Entity, Hsla, InteractiveElement, IntoElement,
    ParentElement, Role, StatefulInteractiveElement, Styled, Subscription, Window, div,
    linear_color_stop, linear_gradient, point, px, relative, rems, rgb, white,
};
use gpui_base::SelectableText;
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::tooltip::Tooltip;
use gpui_component::{Icon, Sizable, h_flex, v_flex};

use super::{Composer, Phase};
use crate::motion;
use crate::theme::{self, ActiveLook, IconName};
use crate::ui::field_menu;
use crate::ui::{by_keyboard, gliding, icon_button, plain_button};

/// A longer answer scrolls, so that "Send" stays in sight.
const HIGHEST: f32 = 200.0;

pub(super) struct Help {
    wish: Entity<InputState>,
    /// The question that is not answered yet.
    asked: Option<Ticket>,
    answer: Option<Result<String, String>>,
    _enter: Subscription,
}

impl Composer {
    /// Only there once an AI is connected. A small spot of color that glows.
    pub(super) fn help_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.model.read(cx).settings.ai.is_none() || self.help.is_some() {
            return None;
        }
        let look = *cx.look();
        let [from, to] = theme::AI.map(|color| Hsla::from(rgb(color)));
        let glow = BoxShadow {
            color: from.opacity(0.45),
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(10.0),
            spread_radius: px(0.0),
            inset: false,
        };
        let spot = div()
            .id("help")
            .debug_selector(|| "help".into())
            .role(Role::Button)
            .aria_label("Write with AI")
            .size(rems(1.625))
            .m(rems(0.1875))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .bg(linear_gradient(
                135.0,
                linear_color_stop(from, 0.0),
                linear_color_stop(to, 1.0),
            ))
            .shadow(vec![glow])
            .hover(|spot| spot.opacity(0.85))
            .tooltip(|window, cx| Tooltip::new("Write with AI").build(window, cx))
            .child(
                Icon::new(IconName::Sparkles)
                    .size(look.size(16.0))
                    .text_color(white()),
            );
        let spot = by_keyboard(spot, &look)
            .on_click(cx.listener(|this, _, window, cx| this.open_help(window, cx)));
        Some(spot.into_any_element())
    }

    fn open_help(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wish =
            cx.new(|cx| InputState::new(window, cx).placeholder("What should it write or change?"));
        wish.update(cx, |wish, cx| wish.focus(window, cx));
        self.help = Some(Help {
            _enter: cx.subscribe(&wish, |this, _, event, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.ask(cx);
                }
            }),
            wish,
            asked: None,
            answer: None,
        });
        cx.notify();
    }

    /// False if it was not open.
    pub(super) fn close_help(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(help) = self.help.take() else {
            return false;
        };
        if let Some(ticket) = help.asked {
            let model = self.model.read(cx);
            model.send(Command::StopAsking(Asked::Text(ticket)));
        }
        cx.notify();
        true
    }

    fn ask(&mut self, cx: &mut Context<Self>) {
        let text = self.text.read(cx).value().to_string();
        let original = self.start.original.clone();
        let Some(help) = &mut self.help else {
            return;
        };
        let wish = help.wish.read(cx).value().trim().to_owned();
        if wish.is_empty() || help.asked.is_some() || self.phase != Phase::Writing {
            return;
        }
        let ticket = self.model.update(cx, |model, _| {
            let ticket = model.next_ticket();
            model.send(Command::Ask(Question::Text {
                ticket,
                wish,
                text,
                original,
            }));
            ticket
        });
        help.asked = Some(ticket);
        help.answer = None;
        cx.notify();
    }

    pub fn helped(
        &mut self,
        ticket: Ticket,
        answer: &Result<String, String>,
        cx: &mut Context<Self>,
    ) {
        if let Some(help) = &mut self.help
            && help.asked == Some(ticket)
        {
            help.asked = None;
            help.answer = Some(answer.clone());
            cx.notify();
        }
    }

    /// Takes the place of the text. Undo brings the old one back.
    fn use_answer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let answer = self.help.as_ref().and_then(|help| help.answer.clone());
        let Some(Ok(answer)) = answer else {
            return;
        };
        self.text.update(cx, |text, cx| {
            let all = 0..text.value().len();
            text.set_selected_range(all, cx);
            text.replace(answer, window, cx);
            text.focus(window, cx);
        });
        self.close_help(cx);
    }

    pub(super) fn help_panel(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let help = self.help.as_ref()?;
        let look = *cx.look();
        let waits = help.asked.is_some();
        let wish = h_flex()
            .w_full()
            .gap_1()
            .child(
                div().flex_1().min_w_0().child(
                    Input::new(&help.wish)
                        .context_menu(field_menu(&help.wish))
                        .appearance(false)
                        .aria_label("What the AI should write")
                        .px_0(),
                ),
            )
            .child(
                plain_button("ask", "Write")
                    .debug_selector(|| "ask".into())
                    .loading(waits)
                    .on_click(cx.listener(|this, _, _, cx| this.ask(cx))),
            )
            .child(
                icon_button("close-help", IconName::Close, "Close the writing help")
                    .small()
                    .text_color(look.ink_secondary)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.close_help(cx);
                    })),
            );
        let answer = help.answer.as_ref().map(|answer| match answer {
            Ok(text) => v_flex()
                .w_full()
                .gap_3()
                .items_start()
                .child(gliding(
                    "answer-glide",
                    div()
                        .id("answer")
                        .w_full()
                        .max_h(look.size(HIGHEST))
                        .text_size(look.text_body())
                        .line_height(relative(1.5))
                        // Behind every text of a message that is on screen too.
                        .child(
                            SelectableText::new("answer-text", text.clone())
                                .document_order(u64::MAX),
                        ),
                ))
                .child(
                    plain_button("use-answer", "Use this text")
                        .debug_selector(|| "use-answer".into())
                        .on_click(cx.listener(|this, _, window, cx| this.use_answer(window, cx))),
                ),
            Err(reason) => v_flex().w_full().child(
                div()
                    .id("help-error")
                    .role(Role::Alert)
                    .aria_label(reason.clone())
                    .text_color(look.negative)
                    .child(reason.clone()),
            ),
        });
        let panel = v_flex()
            .debug_selector(|| "help-panel".into())
            .w_full()
            .flex_none()
            .pl_4()
            .pr_2()
            .py_2()
            .gap_2()
            .rounded(px(8.0))
            .bg(look.fill())
            .text_size(look.text())
            .child(wish)
            .children(answer.map(|answer| motion::arrive(answer.pb_2(), "help-answer")));
        Some(motion::open(panel, "help-panel").into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use crate::composer::tests::composer;
    use crate::demo::DemoState;
    use crate::reader::tests::{click, open_row};
    use crate::shell::tests::open;

    #[gpui::test]
    fn an_answer_waits_until_the_user_takes_it(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        open_row(&shell, cx, |row| row.subject == "Train tickets");
        cx.simulate_keystrokes("r");
        let writing = composer(&shell, cx).unwrap();
        let shown = |cx: &gpui::VisualTestContext| {
            writing.read_with(cx, |composer, cx| composer.shown_text(cx))
        };
        let before = shown(cx);
        click("help", cx);
        cx.simulate_input("Say thanks");
        click("ask", cx);
        assert_eq!(shown(cx), before);
        click("use-answer", cx);
        assert!(shown(cx).contains("Say thanks"), "{}", shown(cx));
        assert!(cx.debug_bounds("help-panel").is_none());
        // The answered message still goes along.
        let whole = writing.read_with(cx, |composer, cx| composer.whole_text(cx));
        assert!(whole.contains(" wrote:\n> The tickets"), "{whole}");
        cx.simulate_keystrokes("ctrl-z");
        assert_eq!(shown(cx), before);
    }

    #[gpui::test]
    fn escape_closes_the_help_before_the_mail(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        cx.simulate_keystrokes("c");
        click("help", cx);
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(cx.debug_bounds("help-panel").is_none());
        assert!(composer(&shell, cx).is_some());
    }
}
