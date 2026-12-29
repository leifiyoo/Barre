use barre_core::mime::is_bidi_control;
use barre_core::protocol::{Density, Row};
use barre_i18n::{t, tn};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, App, Div, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    Pixels, Role, Stateful, StatefulInteractiveElement, Styled, Transformation, Window, div, px,
    size,
};
use gpui_component::{Icon, h_flex};

use crate::motion;
use crate::theme::{ActiveLook, IconName, Look};
use crate::ui::avatar;

/// The column of the senders while the list has the window.
const SENDER: f32 = 200.0;
/// The room for a date.
const DATE: f32 = 72.0;
const LINE: f32 = 20.0;

/// Every row has the same height, so the list never has to measure 100,000 of
/// them.
pub fn height(look: &Look) -> Pixels {
    match look.density {
        Density::Comfortable => look.size(60.0),
        Density::Compact => look.size(34.0),
    }
}

/// One message. `place` and `total` are for screen readers.
///
/// With `narrow` 0 the row is one line in columns, with 1 two lines. Between them
/// each part travels to its other place.
pub fn row(
    row: &Row,
    date: String,
    selected: bool,
    (place, total): (usize, usize),
    narrow: f32,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let look = *cx.look();
    let marks = marks(row, window, cx);
    let compact = look.density == Density::Compact;
    let text = match compact {
        true => one_row(row, date, marks, narrow, &look),
        false => two_rows(row, date, marks, narrow, &look),
    };
    let picture = (!compact).then(|| avatar(&row.address, row.proven, look.size(36.0), cx));
    h_flex()
        .id(("message", row.id.0 as u64))
        .relative()
        .role(Role::ListItem)
        .aria_label(spoken(row, &date_for_ear(row, cx)))
        .aria_selected(selected)
        .aria_position_in_set(place + 1)
        .aria_size_of_set(total)
        .h(height(&look))
        .w_full()
        .px_2p5()
        .gap_3()
        .rounded(px(12.0))
        .text_size(look.text())
        .line_height(look.size(LINE))
        .text_color(look.ink)
        .children(picture)
        .child(text.flex_1().min_w_0().h_full())
        .map(|row| match selected {
            true => row.bg(look.selected),
            false => row.hover(|row| row.bg(look.hover)),
        })
}

fn two_rows(row: &Row, date: String, marks: Vec<AnyElement>, narrow: f32, look: &Look) -> Div {
    // First down and then to the left, or the subject would cross the sender.
    let down = (narrow * 3.0).min(1.0);
    let left = ((narrow - 0.25) / 0.75).max(0.0);
    let between =
        |wide: f32, slim: f32, part| motion::between(look.size(wide), look.size(slim), part);
    let from = sender(row)
        .absolute()
        .left_0()
        .top(between(20.0, 10.0, down));
    let from = match narrow >= 1.0 {
        true => from.right(look.size(DATE)),
        false => from.w(look.size(SENDER - 16.0)),
    };
    let words = h_flex()
        .absolute()
        .left(between(SENDER, 0.0, left))
        .right(between(DATE, 0.0, down))
        .top(between(20.0, 30.0, down))
        .gap_2()
        .children(words(row, narrow, look))
        .children(marks);
    let date = quiet(date, look)
        .absolute()
        .right_0()
        .top(between(20.0, 10.0, down));
    div().relative().child(from).child(words).child(date)
}

fn one_row(row: &Row, date: String, marks: Vec<AnyElement>, narrow: f32, look: &Look) -> Div {
    let from = motion::between(look.size(SENDER - 24.0), look.size(104.0), narrow);
    h_flex()
        .gap_2()
        .child(sender(row).w(from).flex_none())
        .children(words(row, narrow, look))
        .children(marks)
        .child(quiet(date, look).flex_none())
}

fn sender(row: &Row) -> Div {
    div()
        .min_w_0()
        .truncate()
        .font_weight(match row.unread {
            true => FontWeight::SEMIBOLD,
            false => FontWeight::MEDIUM,
        })
        .child(one_line(&row.from))
}

/// The subject, and as far as there is room how the mail begins or what the AI
/// wrote about it. With room for one of them only, the AI's line says more.
fn words(row: &Row, narrow: f32, look: &Look) -> impl Iterator<Item = Div> + use<> {
    let subject = match row.subject.trim() {
        "" => t("(No subject)"),
        subject => subject,
    };
    let alone = narrow >= 1.0;
    let subject = (!(alone && row.summarized)).then(|| {
        div()
            .min_w_0()
            .truncate()
            // What was read steps back.
            .when(!row.unread, |line| line.text_color(look.ink_secondary))
            .when(row.unread && !alone, |line| {
                line.font_weight(FontWeight::MEDIUM)
            })
            .when(alone, |line| line.flex_1())
            .child(one_line(subject))
    });
    let second = (!alone || row.summarized).then(|| second(row, alone, narrow, look));
    subject.into_iter().chain(second)
}

fn second(row: &Row, alone: bool, narrow: f32, look: &Look) -> Div {
    // The mark says that these are not the sender's words.
    let mark = row.summarized.then(|| {
        Icon::new(IconName::Sparkles)
            .size(look.size(12.0))
            .flex_none()
            .text_color(look.ink_secondary)
    });
    let ink = match alone && row.unread {
        true => look.ink,
        false => look.ink_secondary,
    };
    h_flex()
        .flex_1()
        .min_w_0()
        .gap_1()
        .text_color(ink)
        .opacity(if alone { 1.0 } else { 1.0 - narrow })
        .children(mark)
        .child(div().min_w_0().truncate().child(one_line(&row.preview)))
}

/// The flag jumps up when it is set, and the dot shrinks when the mail was read.
fn marks(row: &Row, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
    let look = *cx.look();
    let mut part = |name, here: bool| {
        let id = ElementId::from((name, row.id.0 as u64));
        motion::follow(id, if here { 1.0 } else { 0.0 }, window, cx).max(0.0)
    };
    let (flag, dot) = (part("flag", row.flagged), part("dot", row.unread));
    let icon = |icon| {
        Icon::new(icon)
            .size(look.size(13.0))
            .flex_none()
            .text_color(look.ink_secondary)
    };
    let mut marks = Vec::new();
    if flag > 0.01 {
        let flag = icon(IconName::FlagFill).transform(Transformation::scale(size(flag, flag)));
        marks.push(flag.into_any_element());
    }
    if row.attachments {
        marks.push(icon(IconName::Paperclip).into_any_element());
    }
    if row.unanswered {
        let words = quiet(t("No answer").into(), &look).flex_none();
        marks.push(words.into_any_element());
    }
    if dot > 0.01 {
        let dot = div()
            .size(px(7.0 * dot))
            .flex_none()
            .rounded_full()
            .bg(look.accent);
        // Keeps its room, or the words beside it would tremble.
        let room = h_flex().size(px(7.0)).flex_none().justify_center();
        marks.push(room.child(dot).into_any_element());
    }
    marks
}

fn quiet(text: String, look: &Look) -> Div {
    div()
        .text_size(look.text_small())
        .text_color(look.ink_secondary)
        .child(text)
}

fn date_for_ear(row: &Row, _: &App) -> String {
    super::long_date(row.date, &jiff::tz::TimeZone::system())
}

/// What a screen reader says for a row.
fn spoken(row: &Row, date: &str) -> String {
    let count = tn(row.count as usize, "{n} message", "{n} messages");
    let mut words = Vec::new();
    if row.unread {
        words.push(t("Unread"));
    }
    if row.flagged {
        words.push(t("Pinned"));
    }
    if row.unanswered {
        words.push(t("No answer yet"));
    }
    words.extend([row.from.as_str(), row.subject.as_str()]);
    if row.summarized {
        words.push(&row.preview);
    }
    words.push(date);
    if row.count > 1 {
        words.push(&count);
    }
    if row.attachments {
        words.push(t("Has attachments"));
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
