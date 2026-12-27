//! When a snoozed mail comes back, and where the user asks for it.

use barre_core::protocol::{Command, View};
use barre_i18n::t;
use gpui::{Context, Entity, Window};
use gpui_component::menu::PopupMenu;
use jiff::civil::{Weekday, time};
use jiff::{ToSpan, ZonedDateTime};

use crate::keys;
use crate::model::Model;
use crate::theme::IconName;
use crate::ui::{menu_icon, menu_item, submenu_item};

/// What the user can choose. The time is worked out when they do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    LaterToday,
    Tomorrow,
    Saturday,
    Monday,
}

impl Choice {
    const ALL: [Self; 4] = [
        Self::LaterToday,
        Self::Tomorrow,
        Self::Saturday,
        Self::Monday,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::LaterToday => t("Today, 18:00"),
            Self::Tomorrow => t("Tomorrow, 8:00"),
            Self::Saturday => t("Saturday, 8:00"),
            Self::Monday => t("Monday, 8:00"),
        }
    }

    /// In seconds since 1970. `None` if the choice makes no sense at `now`: the
    /// time has passed, or another choice means the same day.
    pub fn until(self, now: &ZonedDateTime) -> Option<i64> {
        let today = now.date();
        let tomorrow = today.tomorrow().ok()?;
        let next = |day: Weekday| {
            let found = today.nth_weekday(1, day).ok()?;
            (found != tomorrow).then_some(found)
        };
        let (date, hour) = match self {
            Self::LaterToday => (today, 18),
            Self::Tomorrow => (tomorrow, 8),
            // On a Saturday it is a week away, and nobody means that.
            Self::Saturday if today.weekday() == Weekday::Saturday => return None,
            Self::Saturday => (next(Weekday::Saturday)?, 8),
            Self::Monday => (next(Weekday::Monday)?, 8),
        };
        let at = date.to_datetime(time(hour, 0, 0, 0));
        let at = at.to_zoned_datetime(now.time_zone().clone()).ok()?;
        (at > now.saturating_add(1.minute())).then(|| at.timestamp().as_second())
    }

    /// Those that make sense now.
    pub fn offered() -> impl Iterator<Item = Self> {
        let now = ZonedDateTime::now();
        Self::ALL
            .into_iter()
            .filter(move |choice| choice.until(&now).is_some())
    }
}

impl Model {
    /// Whether the list shows mail that can be put away.
    pub fn can_snooze(&self) -> bool {
        match &self.view {
            View::AllInboxes => true,
            View::Folder(id) => self
                .folder(*id)
                .is_some_and(|folder| folder.role == Some(barre_core::protocol::Role::Inbox)),
            _ => false,
        }
    }

    pub fn snooze_targets(&mut self, choice: Choice) {
        if let Some(until) = choice.until(&ZonedDateTime::now()) {
            self.move_targets(|ids| Command::Snooze { ids, until });
        }
    }
}

/// Adds "Remind me" to a menu of mail in an inbox, and "Back to inbox" to one of
/// snoozed mail.
pub fn menu_items(
    menu: PopupMenu,
    model: &Entity<Model>,
    window: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    let model = model.read(cx);
    let (asleep, awake) = (model.view == View::Snoozed, model.can_snooze());
    if asleep {
        return menu.item(
            menu_item(t("Back to inbox"), Some(IconName::Clock)).action(Box::new(keys::Unsnooze)),
        );
    }
    if !awake {
        return menu;
    }
    menu.submenu_with_icon(
        Some(menu_icon(IconName::Clock)),
        t("Remind me"),
        window,
        cx,
        |menu, _, _| {
            Choice::offered().fold(menu, |menu, choice| {
                menu.item(submenu_item(choice.name()).action(Box::new(keys::Snooze { choice })))
            })
        },
    )
}

#[cfg(test)]
mod tests {
    use gpui::{TestAppContext, VisualTestContext};
    use jiff::civil::datetime;
    use jiff::tz::TimeZone;

    use super::*;
    use crate::demo::DemoState;
    use crate::shell::tests::open;

    fn at(day: i8, hour: i8) -> ZonedDateTime {
        let time = datetime(2026, 12, day, hour, 0, 0, 0);
        time.to_zoned_datetime(TimeZone::UTC).unwrap()
    }

    fn offered(now: &ZonedDateTime) -> Vec<Choice> {
        let all = Choice::ALL.into_iter();
        all.filter(|choice| choice.until(now).is_some()).collect()
    }

    #[gpui::test]
    fn a_snoozed_mail_moves_to_its_own_list_and_back(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        let model = shell.read_with(cx, |shell, _| shell.model().clone());
        let subjects = |cx: &mut VisualTestContext| {
            model.read_with(cx, |model, _| {
                let rows = model.rows.iter();
                rows.map(|row| row.subject.clone()).collect::<Vec<_>>()
            })
        };
        let before = subjects(cx);
        let first = model.read_with(cx, |model, _| model.rows[0].id);
        model.update(cx, |model, _| {
            model.open(first);
            // "Tomorrow" is offered at any time of any day.
            model.snooze_targets(Choice::Tomorrow);
        });
        cx.run_until_parked();
        assert_eq!(subjects(cx), before[1..]);
        model.update(cx, |model, _| model.show(View::Snoozed));
        cx.run_until_parked();
        assert_eq!(subjects(cx), before[..1]);
        model.read_with(cx, |model, _| assert!(model.rows[0].wakes.is_some()));
        model.update(cx, |model, _| model.open(first));
        cx.dispatch_action(keys::Unsnooze);
        cx.run_until_parked();
        assert_eq!(subjects(cx), Vec::<String>::new());
    }

    #[test]
    fn a_choice_is_the_next_such_time() {
        use Choice::{LaterToday, Monday, Saturday, Tomorrow};
        // A Wednesday.
        let now = at(23, 14);
        assert_eq!(offered(&now), Choice::ALL);
        let until = |choice: Choice| choice.until(&now).unwrap();
        assert_eq!(until(LaterToday), at(23, 18).timestamp().as_second());
        assert_eq!(until(Tomorrow), at(24, 8).timestamp().as_second());
        assert_eq!(until(Saturday), at(26, 8).timestamp().as_second());
        assert_eq!(until(Monday), at(28, 8).timestamp().as_second());
        // Friday evening: tomorrow is Saturday.
        assert_eq!(offered(&at(25, 19)), [Tomorrow, Monday]);
        // Saturday and Sunday.
        assert_eq!(offered(&at(26, 9)), [LaterToday, Tomorrow, Monday]);
        assert_eq!(offered(&at(27, 9)), [LaterToday, Tomorrow, Saturday]);
    }
}
