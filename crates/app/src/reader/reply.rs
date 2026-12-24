use barre_core::mime::Address;
use barre_core::protocol::Opened;
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Role, StatefulInteractiveElement,
    Styled, div,
};
use gpui_component::h_flex;

use super::ReaderPane;
use crate::keys;
use crate::list::one_line;
use crate::theme::ActiveLook;
use crate::ui::by_keyboard;

/// What a click on the line starts. It names who gets the answer.
fn label(draft: bool, reply_to: &[Address], from: &[Address]) -> String {
    if draft {
        return "Continue writing".into();
    }
    match reply_to.first().or(from.first()) {
        Some(person) => format!("Reply to {}", one_line(person.label())),
        None => "Reply".into(),
    }
}

/// Nobody answers an advertisement, and it needs the room. The menu can still.
fn is_newsletter(opened: &Opened) -> bool {
    opened.designed && opened.message.headers.unsubscribe.is_some()
}

impl ReaderPane {
    /// One line at the foot of the sheet, where a chat has its field. It takes the
    /// place of buttons below the message, and is there however long the mail is.
    pub(super) fn reply_line(
        &self,
        opened: &Opened,
        width: f32,
        cx: &Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        if is_newsletter(opened) {
            return None;
        }
        let look = *cx.look();
        let headers = &opened.message.headers;
        let label = label(opened.draft, &headers.reply_to, &headers.from);
        let line = h_flex()
            .id("reply")
            .role(Role::Button)
            .aria_label(label.clone())
            .debug_selector(|| "reply".into())
            .w_full()
            .h(look.size(44.0))
            .px_4()
            .rounded_full()
            .bg(look.frame)
            .text_size(look.text_body())
            .text_color(look.ink_secondary)
            .cursor_text()
            .hover(|line| line.bg(look.hover))
            .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::Reply), cx))
            .child(div().min_w_0().truncate().child(label));
        Some(
            h_flex().w_full().flex_none().justify_center().child(
                div()
                    .w_full()
                    .max_w(look.size(width))
                    .px_6()
                    .pt_2()
                    .pb_4()
                    .child(by_keyboard(line, &look)),
            ),
        )
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::composer::tests::composer;
    use crate::demo::{DemoState, SHOP};
    use crate::reader::tests::{change, click, open_row};
    use crate::shell::tests::open;

    #[test]
    fn the_line_names_who_gets_the_answer() {
        let person = |name: Option<&str>, email: &str| Address {
            name: name.map(Into::into),
            email: email.into(),
        };
        let mia = [person(Some("Mia\nBerger"), "mia@example.com")];
        let list = [person(None, "list@example.com")];
        assert_eq!(label(false, &[], &mia), "Reply to Mia Berger");
        assert_eq!(label(false, &list, &mia), "Reply to list@example.com");
        assert_eq!(label(false, &[], &[]), "Reply");
        assert_eq!(label(true, &[], &mia), "Continue writing");
    }

    #[gpui::test]
    fn a_click_on_the_line_starts_the_answer(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        open_row(&shell, cx, |_| true);
        click("reply", cx);
        assert!(composer(&shell, cx).is_some());
    }

    #[gpui::test]
    fn a_newsletter_has_no_line_to_answer(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        open_row(&shell, cx, |row| row.from == SHOP);
        assert!(cx.debug_bounds("reply").is_some());
        // Without the worker the demo takes no mail for a designed one.
        change(&shell, cx, |model| {
            let opened = model.opened.as_mut().unwrap();
            std::rc::Rc::make_mut(opened).designed = true;
        });
        assert!(cx.debug_bounds("reply").is_none());
    }
}
