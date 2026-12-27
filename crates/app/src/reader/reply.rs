use barre_core::mime::Address;
use barre_core::protocol::Opened;
use barre_i18n::{t, tf};
use gpui::{Context, InteractiveElement, IntoElement};

use super::ReaderPane;
use crate::composer::{answer_to, same};
use crate::keys;
use crate::list::one_line;
use crate::theme::IconName;
use crate::ui::{bar_button, pressable};

/// Who gets the answer, and how many others. `people` are the recipients the
/// answer will really have.
///
/// The sender decides where answers go. If that is not the address beside their
/// name above the mail, the tooltip shows the address and not the name, because the
/// name is only a claim.
fn label(people: &[Address], from: &[Address]) -> String {
    let Some(first) = people.first() else {
        return t("Reply").into();
    };
    let shown = from.first().is_some_and(|sender| same(sender, first));
    let who = if shown { first.label() } else { &first.email };
    let who = one_line(who);
    match people.len() - 1 {
        0 => tf("Reply to {who}", &[("who", &who)]),
        more => tf(
            "Reply to {who} and {more} more",
            &[("who", &who), ("more", &more.to_string())],
        ),
    }
}

impl ReaderPane {
    /// `None` while an answer is written below the mail.
    pub(super) fn reply_button(
        &self,
        opened: &Opened,
        cx: &Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        if self.answering {
            return None;
        }
        let headers = &opened.message.headers;
        let (icon, name) = match opened.draft {
            true => (IconName::Write, t("Continue writing").to_owned()),
            false => {
                let own = self.model.read(cx).own_addresses();
                (
                    IconName::Reply,
                    label(&answer_to(headers, &own), &headers.from),
                )
            }
        };
        let button = bar_button("reply", icon, name, cx)
            .debug_selector(|| "reply".into())
            .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::Reply), cx));
        Some(pressable("reply-press", button))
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

    fn person(name: Option<&str>, email: &str) -> Address {
        Address {
            name: name.map(Into::into),
            email: email.into(),
        }
    }

    #[test]
    fn the_button_names_who_gets_the_answer() {
        let mia = [person(Some("Mia\nBerger"), "mia@example.com")];
        assert_eq!(label(&mia, &mia), "Reply to Mia Berger");
        assert_eq!(label(&[], &mia), "Reply");
    }

    #[test]
    fn an_answer_that_goes_elsewhere_shows_the_address() {
        let mia = [person(Some("Mia Berger"), "mia@example.com")];
        let other = [
            person(Some("Mia Berger"), "mia@evil.example"),
            person(None, "x@evil.example"),
        ];
        assert_eq!(label(&other, &mia), "Reply to mia@evil.example and 1 more");
    }

    #[gpui::test]
    fn a_click_on_the_button_starts_the_answer(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        open_row(&shell, cx, |_| true);
        click("reply", cx);
        assert!(composer(&shell, cx).is_some());
    }
}
