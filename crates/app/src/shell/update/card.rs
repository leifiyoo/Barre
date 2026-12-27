//! The small card that says a new version is here.

use barre_i18n::{t, tf};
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
        let page = match update {
            Update::Out(tag) => Some(tag.page()),
            _ => None,
        };
        let name = match update {
            Update::Ready(_) | Update::Installing(_) | Update::Out(_) => update.waiting(),
            _ => None,
        };
        let hidden = self.lock.is_some() || self.curtain.is_some();
        let wanted = name.filter(|name| !hidden && self.updates.later.as_ref() != Some(name));
        let (name, part) = motion::staying("update-card-here", wanted, window, cx)?;
        let words = if page.is_some() {
            tf("Barre {version} is out", &[("version", &name)])
        } else {
            tf("Barre {version} is ready", &[("version", &name)])
        };
        let later = quiet_button("update-later", t("Later"))
            .disabled(busy)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.updates.later = Some(name.clone());
                cx.notify();
            }));
        let main = match page {
            Some(page) => primary_button("update-download", t("Download"))
                .on_click(move |_, _, cx| cx.open_url(&page)),
            None => primary_button("update-restart", t("Restart"))
                .loading(busy)
                .disabled(busy)
                .on_click(|_, window, cx| {
                    window.dispatch_action(Box::new(keys::InstallUpdate), cx)
                }),
        };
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
            .child(main);
        Some(
            div()
                .absolute()
                .bottom(px(16.0))
                .right(px(16.0))
                .child(motion::risen(card, part)),
        )
    }
}
