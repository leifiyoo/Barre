//! The appointment of an invitation, above the mail. Only to read: Barre has no
//! calendar.

use barre_core::mime::{Invite, When};
use barre_core::protocol::Opened;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled, div,
    px,
};
use gpui_component::{Icon, h_flex, v_flex};
use jiff::tz::TimeZone;
use jiff::{Timestamp, ZonedDateTime};

use super::ReaderPane;
use crate::theme::{ActiveLook, IconName};

const UNTITLED: &str = "Event without a title";
const CANCELLED: &str = "Cancelled";
const REPEATS: &str = "Repeats. This is the first date.";

/// `Thu, 31 Dec 2026, 14:00 – 15:30`, or the days of one that takes them whole.
/// `None` if the numbers are no dates.
fn time_of(invite: &Invite, here: &TimeZone) -> Option<String> {
    let zoned = |when: When| -> Option<ZonedDateTime> {
        let zone = match when {
            When::At(_) => here.clone(),
            When::Wall(_) | When::Day(_) => TimeZone::UTC,
        };
        let moment = Timestamp::from_second(when.seconds()).ok()?;
        Some(moment.to_zoned_datetime(zone))
    };
    let start = zoned(invite.start)?;
    let end = invite.end.and_then(zoned);
    let whole = matches!(invite.start, When::Day(_));
    let day = "%a, %-d %b %Y";
    let full = if whole { day } else { "%a, %-d %b %Y, %-H:%M" };
    let mut text = start.strftime(full).to_string();
    match end {
        Some(end) if end.date() != start.date() => {
            text = format!("{text} – {}", end.strftime(full));
        }
        Some(end) if !whole => text = format!("{text} – {}", end.strftime("%-H:%M")),
        _ if whole => text.push_str(", all day"),
        _ => {}
    }
    if !invite.zone.is_empty() {
        text = format!("{text} ({})", invite.zone);
    }
    Some(text)
}

impl ReaderPane {
    pub(super) fn invite(&self, opened: &Opened, cx: &mut Context<Self>) -> Option<AnyElement> {
        let invite = opened.message.invite.as_ref()?;
        let time = time_of(invite, &TimeZone::system())?;
        let look = *cx.look();
        let title = match invite.title.as_str() {
            "" => UNTITLED,
            title => title,
        };
        let quiet = |text: String| div().text_color(look.ink_secondary).child(text);
        let lines = v_flex()
            .flex_1()
            .min_w_0()
            .gap_0p5()
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .child(title.to_owned()),
            )
            .child(div().child(time))
            .children((!invite.location.is_empty()).then(|| quiet(invite.location.clone())))
            .children(invite.repeats.then(|| quiet(REPEATS.into())))
            .children(
                invite
                    .cancelled
                    .then(|| div().text_color(look.negative).child(CANCELLED)),
            );
        Some(
            h_flex()
                .debug_selector(|| "invite".into())
                .w_full()
                .items_start()
                .gap_2()
                .p_3()
                .rounded(px(8.0))
                .bg(look.hover)
                .text_size(look.text())
                .child(
                    Icon::new(IconName::Clock)
                        .size(look.size(16.0))
                        .flex_none()
                        .mt_0p5()
                        .text_color(look.ink_secondary),
                )
                .child(lines)
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 14:00 on 31 December 2026 in UTC.
    const NOON: i64 = 1_798_725_600;

    fn told(start: When, end: Option<When>, zone: &str) -> String {
        let invite = Invite {
            title: String::new(),
            location: String::new(),
            start,
            end,
            zone: zone.into(),
            cancelled: false,
            repeats: false,
        };
        time_of(&invite, &TimeZone::fixed(jiff::tz::offset(1))).unwrap_or_default()
    }

    #[test]
    fn a_moment_is_told_in_the_time_of_the_reader() {
        assert_eq!(
            told(When::At(NOON), Some(When::At(NOON + 5_400)), ""),
            "Thu, 31 Dec 2026, 15:00 – 16:30"
        );
        assert_eq!(
            told(When::At(NOON), Some(When::At(NOON + 86_400)), ""),
            "Thu, 31 Dec 2026, 15:00 – Fri, 1 Jan 2027, 15:00"
        );
        assert_eq!(
            told(When::Wall(NOON), None, "Mars/Base"),
            "Thu, 31 Dec 2026, 14:00 (Mars/Base)"
        );
    }

    #[test]
    fn whole_days_have_no_clock() {
        let day = NOON - 14 * 3_600;
        assert_eq!(told(When::Day(day), None, ""), "Thu, 31 Dec 2026, all day");
        assert_eq!(
            told(When::Day(day), Some(When::Day(day + 86_400)), ""),
            "Thu, 31 Dec 2026 – Fri, 1 Jan 2027"
        );
        assert_eq!(told(When::At(i64::MAX), None, ""), "");
    }
}
