//! The text above a mail: it can be marked and copied, and the card under the
//! pointer says every address in full.

use barre_i18n::{t, tf};
use std::rc::Rc;

use barre_core::mime::{Address, Headers};
use gpui::{AnyView, App, Hsla, ParentElement, Styled, Window, div};
use gpui_base::SelectableText;
use gpui_component::tooltip::Tooltip;
use gpui_component::{h_flex, v_flex};
use jiff::tz::TimeZone;

use super::all;
use crate::list::{long_date, one_line};
use crate::theme::ActiveLook;

/// A longer address is cut before its host, which may not be cut.
pub(super) const WHOLE: usize = 40;
/// More addresses of one kind do not fit on a card.
const MOST_DETAILS: usize = 8;

/// Text of the head of a mail, which can be marked and copied. It stands before the
/// body in reading order.
pub(super) fn selectable(id: &'static str, text: String, tint: Option<Hsla>) -> SelectableText {
    let highlights = all::whole(&text, tint);
    SelectableText::new(id, text)
        .highlights(highlights)
        .document_order(0)
}

/// Every name with its address, as the card under the pointer says it.
pub(super) fn details(headers: &Headers) -> Vec<(&'static str, String)> {
    let people = |all: &[Address]| {
        let mut lines: Vec<_> = all
            .iter()
            .take(MOST_DETAILS)
            .map(|one| match &one.name {
                Some(name) => format!("{} <{}>", one_line(name), one_line(&one.email)),
                None => one_line(&one.email),
            })
            .collect();
        if all.len() > MOST_DETAILS {
            lines.push(tf(
                "{n} more",
                &[("n", &(all.len() - MOST_DETAILS).to_string())],
            ));
        }
        lines.join("\n")
    };
    let date = headers
        .date
        .map(|date| long_date(date, &TimeZone::system()));
    let all = [
        (t("From"), people(&headers.from)),
        (t("To"), people(&headers.to)),
        (t("Cc"), people(&headers.cc)),
        (t("Reply to"), people(&headers.reply_to)),
        (t("Date"), date.unwrap_or_default()),
    ];
    all.into_iter()
        .filter(|(_, value)| !value.is_empty())
        .collect()
}

pub(super) fn everyone(
    details: Rc<[(&'static str, String)]>,
    window: &mut Window,
    cx: &mut App,
) -> AnyView {
    Tooltip::element(move |_, cx| {
        let look = cx.look();
        let lines = details.iter().map(|(label, value)| {
            h_flex()
                .items_start()
                .gap_3()
                .child(
                    div()
                        .w(look.size(56.0))
                        .flex_none()
                        .text_color(look.ink_secondary)
                        .child(*label),
                )
                .child(div().min_w_0().child(value.clone()))
        });
        v_flex()
            .max_w(look.size(460.0))
            .gap_1()
            .text_size(look.text_small())
            .children(lines)
    })
    .build(window, cx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_under_the_pointer_says_every_address() {
        let headers = Headers {
            to: vec![Address {
                name: Some("Hide My Email".into()),
                email: "a1b2@privaterelay.appleid.com".into(),
            }],
            ..Headers::default()
        };
        assert_eq!(
            details(&headers),
            [(
                "To",
                "Hide My Email <a1b2@privaterelay.appleid.com>".to_owned()
            )]
        );
    }
}
