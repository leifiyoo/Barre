//! All senders of newsletters, each with a way to unsubscribe.

use barre_core::protocol::MailingList;
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, div};
use gpui_component::v_flex;
use jiff::tz::TimeZone;

use super::page::{group, quiet, row_with_note};
use crate::list::{now, one_line, short_date};
use crate::model::Model;
use crate::reader::{leave, leave_label};
use crate::theme::ActiveLook;
use crate::ui::plain_button;

pub fn page(model: &Entity<Model>, cx: &App) -> AnyElement {
    let data = model.read(cx);
    let Some(lists) = &data.lists else {
        return quiet("Looking through your mail…", cx).into_any_element();
    };
    if lists.is_empty() {
        let none = "No newsletters found. Mail that offers to unsubscribe shows up here.";
        return quiet(none, cx).into_any_element();
    }
    let several = data.accounts.len() > 1;
    let rows = lists.iter().enumerate().map(|(place, list)| {
        let account = data.accounts.iter().find(|one| one.id == list.account);
        let account = account.filter(|_| several).map(|one| one.name.as_str());
        let name = match list.name.trim().is_empty() {
            true => &list.address,
            false => &list.name,
        };
        let value = match list.left {
            true => quiet("Unsubscribed", cx).into_any_element(),
            false => button(
                model,
                place,
                list,
                one_line(name),
                data.leaving.contains(&list.id),
            ),
        };
        row_with_note(one_line(name), note(list, account), value, cx)
    });
    let shown = v_flex().w_full().child(group(rows, cx)).child(
        div().pt_3().text_size(cx.look().text_small()).child(quiet(
            "Nothing is sent until you click. Senders can take some days to stop.",
            cx,
        )),
    );
    shown.into_any_element()
}

fn button(
    model: &Entity<Model>,
    place: usize,
    list: &MailingList,
    name: String,
    busy: bool,
) -> AnyElement {
    let (model, id, way) = (model.clone(), list.id, list.way.clone());
    let label = match busy {
        true => "Unsubscribing…",
        false => leave_label(&way),
    };
    plain_button(("leave", place), label)
        .accessibility_label(format!("{label}: {name}"))
        .loading(busy)
        .on_click(move |_, window, cx| leave(&model, id, &way, window, cx))
        .into_any_element()
}

/// The address is always there: the name is whatever the sender likes.
fn note(list: &MailingList, account: Option<&str>) -> String {
    let count = match list.mails {
        1 => "1 mail".to_owned(),
        many => format!("{many} mails"),
    };
    let latest = short_date(list.latest, now(), &TimeZone::system());
    let mut parts = vec![one_line(&list.address), count, format!("latest {latest}")];
    parts.extend(account.map(one_line));
    parts.join(" · ")
}
