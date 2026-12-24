//! Makes a new address.

use std::rc::Rc;

use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, App, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, Window, div,
};
use gpui_component::{h_flex, v_flex};

use super::{AddressesPane, Way};
use crate::motion;
use crate::settings::{group, picker, quiet, row_with_note};
use crate::theme::ActiveLook;
use crate::ui::{field, plain_button, primary_button, segments};

/// Apple offers no other way in for programs.
const APPLE: &str = "https://www.icloud.com/icloudplus";

impl AddressesPane {
    pub(super) fn form(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let look = *cx.look();
        let has_tags = !self.mailboxes(cx).is_empty();
        let this = cx.weak_entity();
        let choose = move |place: usize, cx: &mut App| {
            // Fails only when the page is closed.
            let _ = this.update(cx, |this, cx| {
                this.way = if place == 0 { Way::Apple } else { Way::Tag };
                this.error = None;
                cx.notify();
            });
        };
        let names = ["From Apple".into(), "With a tag".into()];
        let chosen = usize::from(self.way == Way::Tag);
        let ways = segments(&"Kind".into(), &names, chosen, &Rc::new(choose), cx);
        let parts = match self.way {
            Way::Apple => self.apple_parts(cx),
            Way::Tag => self.tag_parts(cx),
        };
        let error = self.error.clone().map(|error| {
            let line = div()
                .id("address-error")
                .role(Role::Alert)
                .aria_label(error.clone())
                .text_color(look.negative)
                .child(error);
            motion::swap(line, "address-error-in")
        });
        let part = motion::surface("address-error-room", error.is_some(), window, cx);
        let parts = v_flex()
            .w_full()
            .pt_1()
            .pb_4()
            .gap_4()
            .children(parts)
            .child(
                div()
                    .h(look.size(20.0) * part)
                    .overflow_hidden()
                    .when(part == 0.0, |place| place.mt(-look.size(16.0)))
                    .children(error),
            );
        v_flex()
            .gap_4()
            // Without a mailbox for tags there is nothing to choose.
            .when(has_tags, |form| form.child(h_flex().child(ways)))
            .child(group(
                [motion::arrive(parts, ("way", chosen)).into_any_element()],
                cx,
            ))
            .into_any_element()
    }

    fn apple_parts(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let open = plain_button("open-icloud", "Open iCloud").on_click(|_, _, cx| {
            cx.open_url(APPLE);
        });
        let first = row_with_note(
            "Create it at iCloud",
            "Apple forwards the mail, and the shop never sees your address. Needs iCloud+.",
            div().debug_selector(|| "open-icloud".into()).child(open),
            cx,
        );
        vec![
            first.into_any_element(),
            field(&self.address, "New address", cx).into_any_element(),
            self.end_of_form("Save", cx),
        ]
    }

    fn tag_parts(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let look = *cx.look();
        let all = self.mailboxes(cx);
        let chosen = self.mailbox.min(all.len().saturating_sub(1));
        let mut parts = Vec::new();
        if all.len() > 1 {
            let this = cx.weak_entity();
            let names = all.iter().map(|one| one.name.clone().into()).collect();
            let value = picker("Mailbox", names, chosen, move |place, cx| {
                // Fails only when the page is closed.
                let _ = this.update(cx, |this, cx| {
                    this.mailbox = place;
                    cx.notify();
                });
            });
            parts.push(row_with_note("Mailbox", "", value, cx).into_any_element());
        }
        let next = self.next(cx).unwrap_or_default();
        let preview = v_flex()
            .pt_3()
            .gap_1()
            .child(
                div()
                    .debug_selector(|| "next-address".into())
                    .font_weight(FontWeight::MEDIUM)
                    .text_size(look.size(17.0))
                    .child(next),
            )
            .child(
                quiet("Your own address can still be read in it.", cx).text_size(look.text_small()),
            );
        parts.push(preview.into_any_element());
        parts.push(self.end_of_form("Create and copy", cx));
        parts
    }

    /// Both ways end with the name of the shop.
    fn end_of_form(&self, button: &'static str, cx: &mut Context<Self>) -> AnyElement {
        h_flex()
            .w_full()
            .flex_wrap()
            .gap_3()
            .child(div().flex_1().min_w(cx.look().size(180.0)).child(field(
                &self.label,
                "Shop or site",
                cx,
            )))
            .child(
                primary_button("add-address", button)
                    .h(cx.look().size(44.0))
                    .debug_selector(|| "add-address".into())
                    .on_click(cx.listener(|this, _, window, cx| this.add(window, cx))),
            )
            .into_any_element()
    }
}
