//! The accounts, and the way to add one.

use barre_i18n::t;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, div, px,
};
use gpui_component::{Icon, h_flex, v_flex};

use super::{SettingsEvent, SettingsPane, page};
use crate::theme::{ActiveLook, IconName, concentric};
use crate::ui::{avatar, by_keyboard, plain_button};

impl SettingsPane {
    pub(super) fn accounts(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let look = *cx.look();
        // The list shows no signatures or logos. Leave their bytes in the model.
        let accounts: Vec<_> = self
            .model
            .read(cx)
            .accounts
            .iter()
            .map(|account| (account.id, account.name.clone(), account.address.clone()))
            .collect();
        let rows: Vec<_> = accounts
            .into_iter()
            .map(|(id, name, address)| {
                by_keyboard(h_flex().id(("account", id.0 as usize)), &look)
                    .role(Role::Button)
                    .aria_label(format!("{name}, {address}"))
                    .h(look.size(64.0))
                    .mx(px(-12.0))
                    .px_3()
                    .gap_3()
                    .rounded(concentric(page::ROUND, 4.0))
                    .hover(|row| row.bg(look.ink.opacity(0.08)))
                    .child(avatar(&address, false, look.size(40.0), cx))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(div().truncate().font_weight(FontWeight::MEDIUM).child(name))
                            .child(page::quiet(address, cx).truncate()),
                    )
                    .child(
                        Icon::new(IconName::CaretRight)
                            .size(look.size(14.0))
                            .text_color(look.ink_secondary),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_account(id, window, cx);
                    }))
                    .into_any_element()
            })
            .collect();
        let add = plain_button("add-account", t("Add account"))
            .on_click(cx.listener(|_, _, _, cx| cx.emit(SettingsEvent::AddAccount)));
        vec![
            page::group(rows, cx),
            h_flex().pt_4().child(add).into_any_element(),
        ]
    }
}
