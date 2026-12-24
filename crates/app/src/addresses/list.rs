//! The addresses that are in use.

use barre_core::protocol::HiddenAddress;
use gpui::{
    AnyElement, App, Context, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement,
    SharedString, Styled, Window, div,
};
use gpui_component::button::ButtonVariant;
use gpui_component::{WindowExt, h_flex, v_flex};

use super::{AddressesPane, MailTo};
use crate::model::Model;
use crate::motion;
use crate::settings::{change, group, heading, quiet};
use crate::theme::{ActiveLook, IconName};
use crate::ui::{Scene, avatar, icon_button, scene};

impl AddressesPane {
    pub(super) fn list(&self, cx: &mut Context<Self>) -> AnyElement {
        let look = *cx.look();
        let all = self.model.read(cx).settings.hidden_addresses.clone();
        if all.is_empty() {
            return v_flex()
                .w_full()
                .pt_12()
                .items_center()
                .gap_4()
                .child(scene(Scene::Hidden, cx))
                .child(quiet("No addresses yet", cx).text_size(look.text_body()))
                .into_any_element();
        }
        let rows: Vec<_> = all.iter().map(|one| self.line(one, cx)).collect();
        v_flex()
            .child(heading("Your addresses", cx))
            .child(group(rows, cx))
            .into_any_element()
    }

    fn line(&self, one: &HiddenAddress, cx: &mut Context<Self>) -> AnyElement {
        let look = *cx.look();
        let HiddenAddress { address, label } = one.clone();
        let id = |name: &str| SharedString::from(format!("{name}-{address}"));
        let is_copied = self.copied.as_ref().is_some_and(|(one, _)| *one == address);
        let (icon, name) = match is_copied {
            true => (IconName::Check, "Copied"),
            false => (IconName::Copy, "Copy address"),
        };
        let copy = icon_button(id("copy"), icon, name).on_click(cx.listener({
            let address = address.clone();
            move |this, _, _, cx| this.copy(address.clone(), cx)
        }));
        // The check comes in with a short fade, and so does the icon after it.
        let copy = motion::swap(div().child(copy), (id("copied"), usize::from(is_copied)));
        let mail =
            icon_button(id("mail"), IconName::Tray, "Show its mail").on_click(cx.listener({
                let address = address.clone();
                move |_, _, _, cx| cx.emit(MailTo(address.clone()))
            }));
        let remove = icon_button(id("remove"), IconName::Trash, "Remove").on_click({
            let (model, one) = (self.model.clone(), one.clone());
            move |_, window, cx| ask_remove(&model, &one, window, cx)
        });
        let words = v_flex()
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .child(label),
            )
            .child(
                quiet(address.clone(), cx)
                    .truncate()
                    .text_size(look.text_small()),
            );
        let line = h_flex()
            .w_full()
            .min_h(look.size(60.0))
            .gap_3()
            .child(avatar(&address, false, look.size(36.0), cx))
            .child(words)
            .child(
                h_flex()
                    .flex_none()
                    .gap_1()
                    .text_color(look.ink_secondary)
                    .child(copy)
                    .child(div().debug_selector(|| "address-mail".into()).child(mail))
                    .child(
                        div()
                            .debug_selector(|| "address-remove".into())
                            .child(remove),
                    ),
            );
        motion::arrive(line, id("line")).into_any_element()
    }
}

fn ask_remove(model: &Entity<Model>, one: &HiddenAddress, window: &mut Window, cx: &mut App) {
    let (model, one) = (model.clone(), one.clone());
    window.open_alert_dialog(cx, move |dialog, _, _| {
        let (model, address) = (model.clone(), one.address.clone());
        dialog
            .confirm()
            .title(format!("Remove the address for {}?", one.label))
            .description(
                "Barre forgets it, but mail to it still arrives. An address from Apple can be \
                 turned off at iCloud.",
            )
            .ok_text("Remove")
            .ok_variant(ButtonVariant::Danger)
            .on_ok(move |_, _, cx| {
                change(&model, cx, |settings| {
                    settings
                        .hidden_addresses
                        .retain(|one| one.address != address);
                });
                true
            })
    });
}
