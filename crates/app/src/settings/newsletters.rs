//! All senders of newsletters, each with a way to unsubscribe.

use barre_core::protocol::MailingList;
use barre_i18n::{t, tf, tn};
use gpui::{AnyElement, App, Entity, IntoElement, ParentElement, Styled, Window, div};
use gpui_component::v_flex;
use jiff::tz::TimeZone;

use super::page::{group, quiet, row_with_note};
use crate::list::{now, one_line, short_date};
use crate::model::Model;
use crate::motion;
use crate::reader::{leave, leave_label};
use crate::theme::ActiveLook;
use crate::ui::plain_button;

/// About the height of a row, which it gives up as it goes.
const ROW: f32 = 72.0;

/// One that was clicked leaves the list at once, and comes back only if the
/// sender could not be told.
pub fn page(model: &Entity<Model>, window: &mut Window, cx: &mut App) -> AnyElement {
    let data = model.read(cx);
    let Some(lists) = data.lists.clone() else {
        return quiet(t("Looking through your mail…"), cx).into_any_element();
    };
    let several = data.accounts.len() > 1;
    let mut rows = Vec::new();
    for list in &lists {
        let data = model.read(cx);
        let gone = list.left || data.leaving.contains(&list.id);
        let account = data.accounts.iter().find(|one| one.id == list.account);
        let account = account.filter(|_| several).map(|one| one.name.clone());
        let part = motion::surface(("newsletter", list.id.0 as u64), !gone, window, cx);
        if part <= 0.0 {
            continue;
        }
        let name = match list.name.trim().is_empty() {
            true => &list.address,
            false => &list.name,
        };
        let value = button(model, list, one_line(name));
        let row = row_with_note(one_line(name), note(list, account.as_deref()), value, cx);
        rows.push(match part < 1.0 {
            true => row
                .min_h_0()
                .max_h(cx.look().size(ROW) * part)
                .overflow_hidden()
                .opacity(part),
            false => row,
        });
    }
    if rows.is_empty() {
        let none = t("No newsletters yet.");
        return quiet(none, cx).into_any_element();
    }
    let shown = v_flex().w_full().child(group(rows, cx)).child(
        div()
            .pt_3()
            .text_size(cx.look().text_small())
            .child(quiet(t("Unsubscribing can take a few days."), cx)),
    );
    shown.into_any_element()
}

fn button(model: &Entity<Model>, list: &MailingList, name: String) -> AnyElement {
    let (model, id, way) = (model.clone(), list.id, list.way.clone());
    let label = leave_label(&way);
    plain_button(("leave", id.0 as u64), label)
        .accessibility_label(format!("{label}: {name}"))
        .on_click(move |_, window, cx| leave(&model, id, &way, window, cx))
        .into_any_element()
}

/// The address is always there: the name is whatever the sender likes.
fn note(list: &MailingList, account: Option<&str>) -> String {
    let count = match list.mails {
        1 => t("1 mail").to_owned(),
        many => tn(many as usize, "{n} mail", "{n} mails"),
    };
    let latest = short_date(list.latest, now(), &TimeZone::system());
    let mut parts = vec![
        one_line(&list.address),
        count,
        tf("latest {date}", &[("date", &latest)]),
    ];
    if list.ignored {
        parts.push(t("still writes after you unsubscribed").to_owned());
    }
    parts.extend(account.map(one_line));
    parts.join(" · ")
}
