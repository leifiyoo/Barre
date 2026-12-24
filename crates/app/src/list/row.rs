use barre_core::mime::is_bidi_control;
use barre_core::protocol::{Density, Row};
use gpui::prelude::FluentBuilder;
use gpui::{
    App, Div, FontWeight, InteractiveElement, ParentElement, Pixels, Role, Stateful,
    StatefulInteractiveElement, Styled, div, px,
};
use gpui_component::{Icon, h_flex, v_flex};

use crate::theme::{ActiveLook, IconName, Look};
use crate::ui::avatar;

/// Every row has the same height, so the list never has to measure 100,000 of
/// them.
pub fn height(look: &Look) -> Pixels {
    match look.density {
        Density::Comfortable => look.size(76.0),
        Density::Compact => look.size(52.0),
    }
}

/// One message. `place` and `total` are for screen readers.
pub fn row(
    row: &Row,
    date: String,
    selected: bool,
    (place, total): (usize, usize),
    cx: &mut App,
) -> Stateful<Div> {
    let look = *cx.look();
    let comfortable = look.density == Density::Comfortable;
    let weight = if row.unread {
        FontWeight::SEMIBOLD
    } else {
        FontWeight::MEDIUM
    };
    let subject = if row.subject.trim().is_empty() {
        "(No subject)"
    } else {
        &row.subject
    };
    let small_icon = |icon| {
        Icon::new(icon)
            .size(look.size(14.0))
            .flex_none()
            .text_color(look.ink_secondary)
    };

    let first = h_flex()
        .gap_1p5()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_weight(weight)
                .child(one_line(&row.from)),
        )
        .when(row.flagged, |line| {
            line.child(small_icon(IconName::FlagFill))
        })
        .when(row.attachments, |line| {
            line.child(small_icon(IconName::File))
        })
        .child(
            div()
                .flex_none()
                .text_size(look.text_small())
                .text_color(look.ink_secondary)
                .child(date),
        );
    let second = h_flex()
        .gap_1p5()
        .child(div().flex_1().min_w_0().truncate().child(one_line(subject)))
        .when(row.count > 1, |line| {
            line.child(
                div()
                    .flex_none()
                    .text_size(look.text_small())
                    .text_color(look.ink_secondary)
                    .child(row.count.to_string()),
            )
        });
    let text = v_flex()
        .flex_1()
        .min_w_0()
        .gap_0p5()
        .child(first)
        .child(second)
        .when(comfortable, |text| {
            text.child(
                div()
                    .truncate()
                    .text_color(look.ink_secondary)
                    .child(one_line(&row.preview)),
            )
        });
    let dot = div()
        .size(px(6.0))
        .flex_none()
        .rounded_full()
        .when(row.unread, |dot| dot.bg(look.accent));

    h_flex()
        .id(("message", row.id.0 as u64))
        .role(Role::ListItem)
        .aria_label(spoken(row, &date_for_ear(row, cx)))
        .aria_selected(selected)
        .aria_position_in_set(place + 1)
        .aria_size_of_set(total)
        .h(height(&look))
        .w_full()
        .pl_1p5()
        .pr_3()
        .gap_1p5()
        .rounded(px(8.0))
        .text_size(look.text())
        .line_height(look.size(18.0))
        .text_color(look.ink)
        .child(dot)
        .child(
            h_flex()
                .flex_1()
                .min_w_0()
                .gap_2p5()
                .child(avatar(
                    &row.address,
                    look.size(if comfortable { 32.0 } else { 24.0 }),
                    cx,
                ))
                .child(text),
        )
        .map(|row| {
            if selected {
                row.bg(look.selected)
            } else {
                row.hover(|row| row.bg(look.hover))
            }
        })
}

fn date_for_ear(row: &Row, _: &App) -> String {
    super::long_date(row.date, &jiff::tz::TimeZone::system())
}

/// What a screen reader says for a row.
fn spoken(row: &Row, date: &str) -> String {
    let mut words = Vec::new();
    if row.unread {
        words.push("Unread");
    }
    if row.flagged {
        words.push("Flagged");
    }
    words.extend([row.from.as_str(), row.subject.as_str(), date]);
    if row.attachments {
        words.push("Has attachments");
    }
    words.join(", ")
}

/// Text for one line: no line breaks, nothing that turns the line around, and no more characters than a line can
/// ever show, so that a subject of a megabyte costs nothing.
pub fn one_line(text: &str) -> String {
    text.chars()
        .filter(|c| !is_bidi_control(*c))
        .take(300)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_text_is_cut_between_characters() {
        let line = one_line(&"ü👩🏽‍🌾\n".repeat(1000));
        assert_eq!(line.chars().count(), 300);
        assert!(!line.contains('\n'));
        assert_eq!(one_line("Tab\there"), "Tab here");
        // These would turn the rest of the line around.
        assert_eq!(one_line("Mia\u{202E}gro.live\u{2066}"), "Miagro.live");
    }
}
