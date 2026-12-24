use barre_core::mime::is_bidi_control;
use barre_core::protocol::{Density, Row};
use gpui::prelude::FluentBuilder;
use gpui::{
    App, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, Pixels, Role, Stateful,
    StatefulInteractiveElement, Styled, div, px,
};
use gpui_component::{Icon, h_flex, v_flex};

use crate::theme::{ActiveLook, IconName, Look};
use crate::ui::avatar;

/// Every row has the same height, so the list never has to measure 100,000 of
/// them.
pub fn height(look: &Look) -> Pixels {
    match look.density {
        Density::Comfortable => look.size(56.0),
        Density::Compact => look.size(32.0),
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
    let subject = match row.subject.trim() {
        "" => "(No subject)",
        subject => subject,
    };
    let quiet = |text: String| {
        div()
            .flex_none()
            .text_size(look.text_small())
            .text_color(look.ink_secondary)
            .child(text)
    };
    let small_icon = |icon| {
        Icon::new(icon)
            .size(look.size(13.0))
            .flex_none()
            .text_color(look.ink_secondary)
    };
    let from = div()
        .min_w_0()
        .truncate()
        .font_weight(match row.unread {
            true => FontWeight::SEMIBOLD,
            false => FontWeight::MEDIUM,
        })
        .child(one_line(&row.from));
    let subject = div()
        .flex_1()
        .min_w_0()
        .truncate()
        // What was read steps back.
        .when(!row.unread, |line| line.text_color(look.ink_secondary))
        .child(one_line(subject));
    let mut marks = Vec::new();
    if row.flagged {
        marks.push(small_icon(IconName::FlagFill).into_any_element());
    }
    if row.attachments {
        marks.push(small_icon(IconName::Paperclip).into_any_element());
    }
    let dot = div()
        .size(px(7.0))
        .flex_none()
        .rounded_full()
        .when(row.unread, |dot| dot.bg(look.accent));
    let line = || h_flex().w_full().min_w_0().gap_1p5();
    let date = quiet(date);
    let compact = look.density == Density::Compact;
    let text = match compact {
        false => v_flex()
            .gap_0p5()
            .child(line().child(from.flex_1()).child(date))
            .child(
                line()
                    .child(subject)
                    .children(marks)
                    .when(row.unread, |line| line.child(dot)),
            ),
        true => v_flex().child(
            line()
                .child(dot)
                .child(from.w(look.size(104.0)).flex_none())
                .child(subject)
                .children(marks)
                .child(date),
        ),
    };
    let picture = (!compact).then(|| avatar(&row.address, look.size(32.0), cx));

    h_flex()
        .id(("message", row.id.0 as u64))
        .role(Role::ListItem)
        .aria_label(spoken(row, &date_for_ear(row, cx)))
        .aria_selected(selected)
        .aria_position_in_set(place + 1)
        .aria_size_of_set(total)
        .h(height(&look))
        .w_full()
        .px_2p5()
        .gap_2p5()
        .rounded(px(10.0))
        .text_size(look.text())
        .line_height(look.size(18.0))
        .text_color(look.ink)
        .children(picture)
        .child(text.flex_1().min_w_0())
        .map(|row| match selected {
            true => row.bg(look.selected),
            false => row.hover(|row| row.bg(look.hover)),
        })
}

fn date_for_ear(row: &Row, _: &App) -> String {
    super::long_date(row.date, &jiff::tz::TimeZone::system())
}

/// What a screen reader says for a row.
fn spoken(row: &Row, date: &str) -> String {
    let count = format!("{} messages", row.count);
    let mut words = Vec::new();
    if row.unread {
        words.push("Unread");
    }
    if row.flagged {
        words.push("Flagged");
    }
    words.extend([row.from.as_str(), row.subject.as_str(), date]);
    if row.count > 1 {
        words.push(&count);
    }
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
