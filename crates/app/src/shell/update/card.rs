//! The small card that says a new version is here.

use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, Role, StatefulInteractiveElement,
    Styled, Window, div, px,
};
use gpui_component::{Disableable, h_flex};

use crate::keys;
use crate::motion;
use crate::shell::Shell;
use crate::theme::ActiveLook;
use crate::ui::{primary_button, quiet_button};
use crate::updates::Update;

impl Shell {
    pub(in crate::shell) fn update_card(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let look = *cx.look();
        let update = &self.model.read(cx).update;
        let busy = matches!(update, Update::Installing(_));
        let version = match update {
            Update::Ready(version) | Update::Installing(version) => Some(*version),
            _ => None,
        };
        let hidden = self.lock.is_some() || self.curtain.is_some();
        let wanted = version.filter(|version| !hidden && self.updates.later != Some(*version));
        let (version, part) = motion::staying("update-card-here", wanted, window, cx)?;
        let words = format!("Barre {version} is ready");
        let later = quiet_button("update-later", "Later")
            .disabled(busy)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.updates.later = Some(version);
                cx.notify();
            }));
        let restart = primary_button("update-restart", "Restart")
            .loading(busy)
            .disabled(busy)
            .on_click(|_, window, cx| window.dispatch_action(Box::new(keys::InstallUpdate), cx));
        let card = h_flex()
            .id("update-card")
            .debug_selector(|| "update-card".into())
            .role(Role::Status)
            .aria_label(words.clone())
            .occlude()
            .gap_2()
            .p_2()
            // Round like the buttons inside, so that the corners run alongside.
            .rounded_full()
            .border_1()
            .border_color(look.ring())
            .bg(look.pane())
            .shadow(look.lift())
            .text_size(look.text())
            .child(div().pl_3().pr_2().child(words))
            .child(later)
            .child(restart);
        Some(
            div()
                .absolute()
                .bottom(px(16.0))
                .right(px(16.0))
                .child(motion::risen(card, part)),
        )
    }
}
