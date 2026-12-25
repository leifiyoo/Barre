//! Choosing when a mail goes out.

use gpui::{
    Anchor, AppContext, Context, Entity, IntoElement, ParentElement, Styled, Subscription, Window,
    div,
};
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::input::{InputEvent, InputState};
use gpui_component::menu::PopupMenuItem;
use gpui_component::{Sizable, h_flex, v_flex};
use jiff::ZonedDateTime;
use jiff::civil::{Date, Time, Weekday};

use super::Composer;
use crate::theme::ActiveLook;
use crate::ui::{dropdown, field, menu_item, quiet_button};

const PAST: &str = "Choose a time that is still to come.";
const MORNING: i8 = 8;
const EVENING: i8 = 18;

/// The fields for a time of the user's own.
pub(super) struct Plan {
    day: Entity<InputState>,
    time: Entity<InputState>,
    _fields: [Subscription; 2],
}

/// The times that are offered, with what they are called.
fn presets(now: &ZonedDateTime) -> Vec<(&'static str, i64)> {
    let at = |day: Date, hour: i8| {
        let time = day
            .at(hour, 0, 0, 0)
            .to_zoned_datetime(now.time_zone().clone());
        time.ok().map(|time| time.timestamp().as_second())
    };
    let today = now.date();
    let mut all = vec![("Send in 1 hour", Some(now.timestamp().as_second() + 3600))];
    // Not if the hour above is about as late.
    if now.hour() < EVENING - 1 {
        all.push(("Send today at 18:00", at(today, EVENING)));
    }
    let tomorrow = today.tomorrow().ok();
    all.push((
        "Send tomorrow at 8:00",
        tomorrow.and_then(|day| at(day, MORNING)),
    ));
    let monday = today.nth_weekday(1, Weekday::Monday).ok();
    if monday != tomorrow {
        all.push((
            "Send Monday at 8:00",
            monday.and_then(|day| at(day, MORNING)),
        ));
    }
    all.into_iter()
        .filter_map(|(name, time)| Some((name, time?)))
        .collect()
}

/// The time that the fields stand for. The error is a sentence.
fn chosen(day: &str, time: &str, now: &ZonedDateTime) -> Result<i64, &'static str> {
    let day = day.trim();
    let day = day
        .parse::<Date>()
        .or_else(|_| Date::strptime("%d.%m.%Y", day))
        .map_err(|_| "Write the day as 2026-12-31 or 31.12.2026.")?;
    let time = Time::strptime("%H:%M", time.trim()).map_err(|_| "Write the time as 14:30.")?;
    let at = day
        .to_datetime(time)
        .to_zoned_datetime(now.time_zone().clone())
        .map_err(|_| PAST)?;
    let at = at.timestamp().as_second();
    match at > now.timestamp().as_second() {
        true => Ok(at),
        false => Err(PAST),
    }
}

impl Composer {
    /// The time in the fields, or `None` if the mail goes out now.
    pub(super) fn planned_time(&self, cx: &Context<Self>) -> Result<Option<i64>, &'static str> {
        let Some(plan) = &self.plan else {
            return Ok(None);
        };
        let (day, time) = (plan.day.read(cx).value(), plan.time.read(cx).value());
        chosen(&day, &time, &ZonedDateTime::now()).map(Some)
    }

    fn choose_time(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let tomorrow = ZonedDateTime::now().date().tomorrow();
        let tomorrow = tomorrow.map_or_else(|_| String::new(), |day| day.to_string());
        let mut field =
            |value: String| cx.new(|cx| InputState::new(window, cx).default_value(value));
        let (day, time) = (field(tomorrow), field(format!("{MORNING:02}:00")));
        time.update(cx, |time, cx| time.focus(window, cx));
        let enter = |this: &mut Self, event: &InputEvent, cx: &mut Context<Self>| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.send(cx);
            }
        };
        self.plan = Some(Plan {
            _fields: [
                cx.subscribe(&day, move |this, _, event, cx| enter(this, event, cx)),
                cx.subscribe(&time, move |this, _, event, cx| enter(this, event, cx)),
            ],
            day,
            time,
        });
        cx.notify();
    }

    /// The button beside "Send".
    pub(super) fn later_button(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let this = cx.entity().downgrade();
        let button = Button::new("send-later-button")
            .ghost()
            .small()
            .label("Send later")
            .text_color(cx.look().ink_secondary);
        dropdown(
            "send-later",
            button,
            Anchor::BottomRight,
            move |menu, _, _| {
                let all = presets(&ZonedDateTime::now()).into_iter();
                let menu = all.fold(menu, |menu, (name, at)| {
                    let this = this.clone();
                    menu.item(menu_item(name, None).on_click(move |_, _, cx| {
                        // Fails only when the composer is gone.
                        let _ = this.update(cx, |this, cx| this.send_at(Some(at), cx));
                    }))
                });
                let this = this.clone();
                menu.item(
                    menu_item("Choose a time…", None).on_click(move |_, window, cx| {
                        let _ = this.update(cx, |this, cx| this.choose_time(window, cx));
                    }),
                )
                .separator()
                .item(PopupMenuItem::label("Barre must be running then"))
            },
        )
    }

    /// Day and time, once the user wants their own.
    pub(super) fn plan_row(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let look = *cx.look();
        let plan = self.plan.as_ref()?;
        let input = |state: &Entity<InputState>, name: &'static str, width: f32| {
            div().w(look.size(width)).child(field(state, name, cx))
        };
        Some(
            v_flex()
                .w_full()
                .flex_none()
                .gap_1()
                .text_size(look.text())
                .child(
                    h_flex()
                        .w_full()
                        .flex_wrap()
                        .gap_2()
                        .child(input(&plan.day, "Day", 140.0))
                        .child(input(&plan.time, "Time", 88.0))
                        .child(quiet_button("send-now", "Not later").on_click(cx.listener(
                            |this, _, _, cx| {
                                this.plan = None;
                                this.error = None;
                                cx.notify();
                            },
                        ))),
                )
                .child(
                    div()
                        .text_color(look.ink_secondary)
                        .child("Barre must be running then."),
                ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::tz::TimeZone;

    /// Wednesday, 23 December 2026, 14:00 in UTC.
    fn wednesday() -> ZonedDateTime {
        jiff::civil::date(2026, 12, 23)
            .at(14, 0, 0, 0)
            .to_zoned_datetime(TimeZone::UTC)
            .unwrap()
    }

    #[test]
    fn the_offered_times_are_all_to_come() {
        let now = wednesday();
        let names: Vec<_> = presets(&now).iter().map(|one| one.0).collect();
        assert_eq!(
            names,
            [
                "Send in 1 hour",
                "Send today at 18:00",
                "Send tomorrow at 8:00",
                "Send Monday at 8:00"
            ]
        );
        let start = now.timestamp().as_second();
        assert!(presets(&now).iter().all(|one| one.1 > start));
    }

    #[test]
    fn both_ways_to_write_a_day_work() {
        let now = wednesday();
        let iso = chosen("2026-12-24", "8:30", &now);
        assert_eq!(iso, chosen(" 24.12.2026 ", "08:30", &now));
        assert!(iso.is_ok());
        assert_eq!(chosen("2026-12-23", "13:00", &now), Err(PAST));
        assert!(chosen("soon", "8:00", &now).is_err());
        assert!(chosen("2026-12-24", "25:00", &now).is_err());
    }
}
