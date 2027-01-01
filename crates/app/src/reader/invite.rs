//! The appointment of an invitation, above the mail, with an answer for who
//! invited. Barre has no calendar.

use barre_core::mime::{Answer, Invite, When};
use barre_core::protocol::{Command, MessageId, Opened};
use barre_i18n::{key, t};
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled, div,
    px,
};
use gpui_component::{Disableable, Icon, h_flex, v_flex};
use jiff::tz::TimeZone;
use jiff::{Timestamp, ZonedDateTime};

use super::ReaderPane;
use crate::list::write_date as write;
use crate::theme::{ActiveLook, IconName};
use crate::ui::plain_button;

const UNTITLED: &str = key("Event without a title");
const CANCELLED: &str = key("Cancelled");
const REPEATS: &str = key("Repeats. This is the first date.");
const ANSWERS: [(Answer, &str, &str); 3] = [
    (Answer::Accept, key("Accept"), key("You accepted.")),
    (Answer::Maybe, key("Maybe"), key("You answered maybe.")),
    (Answer::Decline, key("Decline"), key("You declined.")),
];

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
    let day = key("%a, %-d %b %Y");
    let full = if whole {
        day
    } else {
        key("%a, %-d %b %Y, %-H:%M")
    };
    let mut text = write(full, &start);
    match end {
        Some(end) if end.date() != start.date() => {
            text = format!("{text} – {}", write(full, &end));
        }
        Some(end) if !whole => text = format!("{text} – {}", end.strftime("%-H:%M")),
        _ if whole => text.push_str(t(", all day")),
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
            "" => t(UNTITLED),
            title => title,
        };
        let answer = self.answers(invite, cx);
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
            .children(invite.repeats.then(|| quiet(t(REPEATS).into())))
            .children(
                invite
                    .cancelled
                    .then(|| div().text_color(look.negative).child(t(CANCELLED))),
            )
            .children(answer);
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

impl ReaderPane {
    /// Three buttons, and after a click what was answered.
    fn answers(&self, invite: &Invite, cx: &mut Context<Self>) -> Option<AnyElement> {
        let rsvp = invite.rsvp.as_ref()?;
        let model = self.model.read(cx);
        let id = model.open.filter(|id| !id.is_file())?;
        // Nobody answers their own invitation.
        let own = model.own_addresses();
        let mine = own
            .iter()
            .any(|one| one.email.eq_ignore_ascii_case(&rsvp.organizer));
        if mine {
            return None;
        }
        if let Some((_, told)) = self.answered.filter(|(answered, _)| *answered == id) {
            let color = cx.look().ink_secondary;
            return Some(
                div()
                    .pt_1()
                    .text_color(color)
                    .child(t(told))
                    .into_any_element(),
            );
        }
        let buttons = ANSWERS.iter().map(|(answer, name, told)| {
            let (answer, told) = (*answer, *told);
            let button = plain_button(*name, t(name))
                .disabled(self.invite_reply.is_some())
                .on_click(
                    cx.listener(move |this, _, _, cx| this.answer_invite(id, answer, told, cx)),
                );
            let name = *name;
            div()
                .debug_selector(move || format!("invite-{name}"))
                .child(button)
        });
        Some(h_flex().pt_1().gap_2().children(buttons).into_any_element())
    }

    pub(super) fn answer_invite(
        &mut self,
        id: MessageId,
        answer: Answer,
        told: &'static str,
        cx: &mut Context<Self>,
    ) {
        if self.invite_reply.is_some()
            || self.answered.is_some_and(|(previous, _)| previous == id)
            || self.model.read(cx).open != Some(id)
        {
            return;
        }
        let (queued, receipt) = async_channel::bounded(1);
        self.wait_for_invite(id, told, receipt, cx);
        self.model
            .read(cx)
            .send(Command::AnswerInvite { id, answer, queued });
    }

    /// A new database may reuse the same numeric message IDs.
    pub(crate) fn forget_invites(&mut self) {
        self.invite_reply = None;
        self.answered = None;
    }

    fn wait_for_invite(
        &mut self,
        id: MessageId,
        told: &'static str,
        receipt: async_channel::Receiver<()>,
        cx: &mut Context<Self>,
    ) {
        self.invite_reply = Some(cx.spawn(async move |this, cx| {
            let queued = receipt.recv().await.is_ok();
            let _ = this.update(cx, |this, cx| {
                this.invite_reply = None;
                if queued {
                    this.answered = Some((id, told));
                }
                cx.notify();
            });
        }));
        cx.notify();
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
            rsvp: None,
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

    #[gpui::test]
    fn a_failed_reply_can_be_retried_and_only_its_receipt_shows_success(
        cx: &mut gpui::TestAppContext,
    ) {
        let (shell, cx) = crate::shell::tests::open(crate::demo::DemoState::Normal, cx);
        let reader = shell.read_with(cx, |shell, _| shell.reader().clone());
        let id = MessageId(42);
        for accepted in [false, true] {
            let (queued, receipt) = async_channel::bounded(1);
            reader.update(cx, |reader, cx| {
                reader.wait_for_invite(id, "You accepted.", receipt, cx)
            });
            reader.read_with(cx, |reader, _| {
                assert!(reader.invite_reply.is_some());
                assert!(reader.answered.is_none());
            });
            if accepted {
                queued.try_send(()).unwrap();
            }
            drop(queued);
            cx.run_until_parked();
            reader.read_with(cx, |reader, _| {
                assert!(reader.invite_reply.is_none());
                assert_eq!(reader.answered.map(|(id, _)| id), accepted.then_some(id));
            });
        }
    }

    #[gpui::test]
    fn resetting_discards_answers_and_late_receipts_for_reused_ids(cx: &mut gpui::TestAppContext) {
        use barre_core::protocol::Event;
        let (shell, cx) = crate::shell::tests::open(crate::demo::DemoState::Normal, cx);
        let reader = shell.read_with(cx, |shell, _| shell.reader().clone());
        let id = MessageId(42);
        let (old, pending) = async_channel::bounded(1);
        reader.update(cx, |reader, cx| {
            reader.answered = Some((id, "You accepted."));
            reader.wait_for_invite(MessageId(43), "You declined.", pending, cx);
        });
        cx.update(|window, cx| {
            shell.update(cx, |shell, cx| {
                shell.take(Event::StartedOver, None, window, cx)
            })
        });
        cx.run_until_parked();
        assert!(old.try_send(()).is_err());
        let (new, pending) = async_channel::bounded(1);
        reader.update(cx, |reader, cx| {
            assert!(reader.answered.is_none() && reader.invite_reply.is_none());
            reader.wait_for_invite(id, "You declined.", pending, cx);
        });
        new.try_send(()).unwrap();
        cx.run_until_parked();
        reader.read_with(cx, |reader, _| {
            assert_eq!(reader.answered, Some((id, "You declined.")))
        });
    }

    #[gpui::test]
    fn an_invitation_is_answered_with_one_click(cx: &mut gpui::TestAppContext) {
        let (shell, cx) = crate::shell::tests::open(crate::demo::DemoState::Normal, cx);
        let model = shell.read_with(cx, |shell, _| shell.model().clone());
        let rows = model.read_with(cx, |model, _| model.rows.clone());
        let found = rows.iter().any(|row| {
            model.update(cx, |model, cx| {
                model.open(row.id);
                cx.notify();
            });
            cx.run_until_parked();
            model.read_with(cx, |model, _| {
                let opened = model.opened.as_ref();
                opened.is_some_and(|opened| opened.message.invite.is_some())
            })
        });
        assert!(found, "the demo has an invitation");
        let accept = cx.debug_bounds("invite-Accept").expect("a button");
        cx.simulate_click(accept.center(), gpui::Modifiers::default());
        cx.run_until_parked();
        assert!(cx.debug_bounds("invite-Accept").is_none());
    }
}
