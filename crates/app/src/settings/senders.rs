//! The senders whose images load by themselves, and the blocked ones.

use barre_core::protocol::Settings;
use barre_i18n::t;
use gpui::{AnyElement, App, Entity, InteractiveElement, ParentElement, Styled, div};
use gpui_component::{Sizable, h_flex};

use super::page::{change, group, quiet, row};
use crate::model::Model;
use crate::theme::{ActiveLook, IconName};
use crate::ui::icon_button;

type List = fn(&mut Settings) -> &mut Vec<String>;

/// Both lists in one, each address with what happens to its mail.
pub fn list(model: &Entity<Model>, cx: &App) -> AnyElement {
    let settings = &model.read(cx).settings;
    let trusted: List = |all| &mut all.trusted_senders;
    let blocked: List = |all| &mut all.blocked_senders;
    let all: Vec<_> = (settings.blocked_senders.iter())
        .map(|one| (one.clone(), t("Blocked"), blocked))
        .chain(
            (settings.trusted_senders.iter()).map(|one| (one.clone(), t("Images load"), trusted)),
        )
        .collect();
    if all.is_empty() {
        let none = quiet(t("No blocked or trusted senders"), cx).py_3();
        return group([none], cx);
    }
    let rows = all
        .into_iter()
        .enumerate()
        .map(|(place, (address, what, list))| {
            let (model, gone) = (model.clone(), address.clone());
            let remove = icon_button(("remove-sender", place), IconName::Close, t("Remove"))
                .small()
                .on_click(move |_, _, cx| {
                    change(&model, cx, |settings| {
                        list(settings).retain(|one| *one != gone);
                    });
                });
            let value = h_flex()
                .gap_3()
                .child(quiet(what, cx).text_size(cx.look().text_small()))
                .child(
                    div()
                        .debug_selector(|| "remove-sender".into())
                        .child(remove),
                );
            row(address, value, cx)
        });
    group(rows, cx)
}
