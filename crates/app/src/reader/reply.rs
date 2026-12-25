use barre_core::mime::Address;
use barre_core::protocol::Opened;
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Role, StatefulInteractiveElement,
    Styled, div,
};
use gpui_component::h_flex;

use super::ReaderPane;
use crate::composer::{answer_to, same};
use crate::keys;
use crate::list::one_line;
use crate::theme::ActiveLook;
use crate::ui::{by_keyboard, floating};

/// Who gets the answer, and how many others. `people` are the recipients the
/// answer will really have.
///
/// The sender decides where answers go. If that is not the address beside their
/// name above the mail, the line shows the address and not the name, because the
/// name is only a claim.
fn label(people: &[Address], from: &[Address]) -> (String, Option<String>) {
    let Some(first) = people.first() else {
        return ("Reply".into(), None);
    };
    let shown = from.first().is_some_and(|sender| same(sender, first));
    let who = if shown { first.label() } else { &first.email };
    let more = people.len() - 1;
    (
        format!("Reply to {}", one_line(who)),
        (more > 0).then(|| format!("and {more} more")),
    )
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
        if self.answering || is_newsletter(opened) {
            return None;
        }
        let look = *cx.look();
        let headers = &opened.message.headers;
        let (label, more) = match opened.draft {
            true => ("Continue writing".into(), None),
            false => {
                let own = self.model.read(cx).own_addresses();
                label(&answer_to(headers, &own), &headers.from)
            }
        };
        let spoken = match &more {
            Some(more) => format!("{label} {more}"),
            None => label.clone(),
        };
        let line = h_flex()
            .id("reply")
            .role(Role::Button)
            .aria_label(spoken)
            .debug_selector(|| "reply".into())
            .w_full()
            .h(look.size(48.0))
            .px_5()
            .gap_1()
            .rounded_full()
            .text_size(look.text_body())
            .text_color(look.ink)
            .cursor_text()
            .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::Reply), cx))
            .child(div().min_w_0().truncate().child(label))
            // Stays in sight when the name is long.
            .children(more.map(|more| div().flex_none().child(more)));
        Some(
            h_flex()
                .absolute()
                .bottom_0()
                .left_0()
                .right_0()
                .justify_center()
                .child(
                    div()
                        .w_full()
                        .max_w(look.size(width))
                        .px_6()
                        .pb_4()
                        .child(floating("reply-glass").child(by_keyboard(line, &look))),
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

    fn person(name: Option<&str>, email: &str) -> Address {
        Address {
            name: name.map(Into::into),
            email: email.into(),
        }
    }

    #[test]
    fn the_line_names_who_gets_the_answer() {
        let mia = [person(Some("Mia\nBerger"), "mia@example.com")];
        assert_eq!(label(&mia, &mia), ("Reply to Mia Berger".into(), None));
        assert_eq!(label(&[], &mia), ("Reply".into(), None));
    }

    #[test]
    fn an_answer_that_goes_elsewhere_shows_the_address() {
        let mia = [person(Some("Mia Berger"), "mia@example.com")];
        let other = [
            person(Some("Mia Berger"), "mia@evil.example"),
            person(None, "x@evil.example"),
        ];
        assert_eq!(
            label(&other, &mia),
            (
                "Reply to mia@evil.example".into(),
                Some("and 1 more".into())
            )
        );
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
