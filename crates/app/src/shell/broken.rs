//! What fills the window when the stored mail cannot be opened. A message at the
//! edge would leave an empty Barre that looks as if all mail were gone.

use barre_core::protocol::Command;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, Window, div,
};
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::{Disableable, Sizable, WindowExt, v_flex};

use super::Shell;
use super::pages::Page;
use crate::settings::ask_delete_all;
use crate::theme::ActiveLook;
use crate::ui::primary_button;

const LOST: &str = "Accounts and settings are deleted from this computer. Add your accounts \
                    again, and Barre gets the mail from the server. Drafts and mail in the \
                    outbox that are not on the server yet are lost.";

impl Shell {
    pub(super) fn cannot_open(
        &mut self,
        reason: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.close_all_dialogs(cx);
        self.page = Page::Broken {
            reason,
            trying: false,
        };
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn open_again(&mut self, cx: &mut Context<Self>) {
        if let Page::Broken { trying, .. } = &mut self.page {
            *trying = true;
            self.model.read(cx).send(Command::OpenAgain);
            cx.notify();
        }
    }

    pub(super) fn broken(reason: &str, trying: bool, cx: &Context<Self>) -> AnyElement {
        let look = *cx.look();
        let again = primary_button("open-again", "Try again")
            .loading(trying)
            .on_click(cx.listener(|this, _, _, cx| this.open_again(cx)));
        let delete = Button::new("delete-broken")
            .ghost()
            .small()
            .label("Delete all data")
            .text_color(look.negative)
            .disabled(trying)
            .on_click(cx.listener(|this, _, window, cx| {
                ask_delete_all(&this.model, LOST, window, cx);
            }));
        let text = v_flex()
            .id("cannot-open")
            .role(Role::Alert)
            .aria_label(format!("Your mail cannot be opened. {reason}"))
            .gap_2()
            .text_center()
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Your mail cannot be opened"),
            )
            .child(
                div()
                    .text_color(look.ink_secondary)
                    .child(reason.to_owned()),
            );
        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .bg(look.canvas)
            .text_size(look.text())
            .child(
                v_flex()
                    .w(look.size(360.0))
                    .gap_3()
                    .items_center()
                    .child(text)
                    .child(div().mt_3().child(again))
                    .child(delete),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::*;
    use crate::demo::DemoState;
    use crate::shell::tests::open;

    #[gpui::test]
    fn mail_that_cannot_be_opened_can_be_tried_again(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::CannotOpen, cx);
        let broken = |shell: &Shell| matches!(shell.page, Page::Broken { trying: false, .. });
        assert!(shell.read_with(cx, |shell, _| broken(shell)));
        // Nothing else opens over it.
        cx.simulate_keystrokes("escape ctrl-, c ctrl-k ctrl-l");
        cx.run_until_parked();
        assert!(shell.read_with(cx, |shell, _| broken(shell) && !shell.is_locked()));
        assert!(!cx.update(|window, cx| window.has_active_dialog(cx)));
        shell.update(cx, |shell, cx| shell.open_again(cx));
        cx.run_until_parked();
        shell.read_with(cx, |shell, cx| {
            assert!(shell.shows_mail() && !shell.model().read(cx).rows.is_empty());
        });
    }

    #[gpui::test]
    fn deleting_all_data_leads_to_the_setup(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::CannotOpen, cx);
        shell.read_with(cx, |shell, cx| {
            shell.model().read(cx).send(Command::DeleteAllData);
        });
        cx.run_until_parked();
        assert!(shell.read_with(cx, |shell, _| shell.setup().is_some()));
    }
}
