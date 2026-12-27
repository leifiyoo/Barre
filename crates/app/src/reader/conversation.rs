use barre_core::protocol::{MessageId, Row};
use barre_i18n::{t, tn};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, div, px,
};
use gpui_component::{h_flex, v_flex};
use jiff::tz::TimeZone;

use super::ReaderPane;
use crate::layout::BAR;
use crate::list::{now, one_line, short_date};
use crate::motion;
use crate::theme::ActiveLook;
use crate::ui::by_keyboard;

/// Lines above the open message. With more, it would start further down than
/// the eye does.
const FEW: usize = 3;

/// A subject without what answering put before it.
pub(super) fn topic(subject: &str) -> &str {
    let mut rest = subject.trim();
    while let Some((start, after)) = rest.split_once(':') {
        if !["re", "aw"]
            .iter()
            .any(|one| start.eq_ignore_ascii_case(one))
        {
            break;
        }
        rest = after.trim_start();
    }
    rest
}

/// What a line says first. A draft must not pass for a mail that went out.
fn who(row: &Row) -> String {
    match row.draft {
        true => t("Draft").to_owned(),
        false => one_line(&row.from),
    }
}

/// The messages before and after the open one.
fn around(rows: &[Row], open: Option<MessageId>) -> (&[Row], &[Row]) {
    let place = rows.iter().position(|row| Some(row.id) == open);
    let Some((older, rest)) = place.and_then(|place| rows.split_at_checked(place)) else {
        return (&[], &[]);
    };
    (older, rest.get(1..).unwrap_or_default())
}

impl ReaderPane {
    /// The lines around the open message. While an answer is written, the draft
    /// of it is not shown beside it.
    fn lines(&self, cx: &Context<Self>) -> Vec<Row> {
        let model = self.model.read(cx);
        let rows = model.conversation.iter();
        let rows = rows.filter(|row| !(self.answering && row.draft) || Some(row.id) == model.open);
        rows.cloned().collect()
    }

    /// The older messages of the conversation, folded. The last few, until the
    /// user asks for all.
    pub(super) fn older(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let rows = self.lines(cx);
        let (older, _) = around(&rows, self.model.read(cx).open);
        // One line that says "1 older message" would only cost a click.
        let fitting = match older.len().saturating_sub(FEW) {
            1 => 0,
            hidden => hidden,
        };
        // Kept for the visit, or lines would come and go with each turn.
        let kept = self.turn.folded.get().unwrap_or(fitting);
        if !rows.is_empty() {
            self.turn.folded.set(Some(kept));
        }
        let hidden = match self.all_older {
            true => 0,
            false => kept.min(older.len()),
        };
        let look = *cx.look();
        let more = (hidden > 0).then(|| {
            let label = tn(hidden, "{n} older message", "{n} older messages");
            by_keyboard(
                div()
                    .id("all-older")
                    .role(Role::Button)
                    .aria_label(label.clone())
                    .px_2()
                    .py_1p5()
                    .rounded(px(8.0))
                    .text_size(look.text())
                    .text_color(look.ink_secondary)
                    .hover(|line| line.bg(look.hover)),
                &look,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.all_older = true;
                cx.notify();
            }))
            .child(label)
        });
        let shown = older.get(hidden..).unwrap_or_default();
        self.folded("older", more.map(IntoElement::into_any_element), shown, cx)
    }

    pub(super) fn newer(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let rows = self.lines(cx);
        let (_, newer) = around(&rows, self.model.read(cx).open);
        self.folded("newer", None, newer, cx)
    }

    fn folded(
        &self,
        name: &'static str,
        more: Option<AnyElement>,
        rows: &[Row],
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if rows.is_empty() {
            return None;
        }
        let lines: Vec<_> = rows.iter().map(|row| self.line(row, cx)).collect();
        Some(
            v_flex()
                .id(name)
                .role(Role::List)
                .aria_label(match name {
                    "older" => t("Older messages of the conversation"),
                    _ => t("Newer messages of the conversation"),
                })
                .w_full()
                // The text of a line stands below the text around it.
                .px_neg_2()
                .children(more)
                .children(lines)
                .into_any_element(),
        )
    }

    fn line(&self, row: &Row, cx: &mut Context<Self>) -> AnyElement {
        let look = *cx.look();
        let id = row.id;
        let date = short_date(row.date, now(), &TimeZone::system());
        let from = who(row);
        let draft = row.draft;
        let state = if row.unread { t("Unread, ") } else { "" };
        let line = h_flex()
            .id(("folded", id.0 as u64))
            .role(Role::Button)
            .aria_label(format!("{state}{from}, {date}"))
            .debug_selector(move || format!("folded-{}", id.0))
            .w_full()
            .min_w_0()
            .h(look.size(32.0))
            .px_2()
            .gap_2p5()
            .rounded(px(8.0))
            .text_size(look.text())
            .hover(|line| line.bg(look.hover));
        by_keyboard(line.relative(), &look)
            .child(self.turn.note(id))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.turn.click(id);
                this.model.update(cx, |model, cx| {
                    model.turn_to(id);
                    cx.notify();
                });
            }))
            .child(
                div()
                    .flex_none()
                    .max_w_1_3()
                    .truncate()
                    .when(row.unread, |name| name.font_weight(FontWeight::SEMIBOLD))
                    .when(draft, |name| name.text_color(look.accent))
                    .child(from),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(look.ink_secondary)
                    .child(one_line(&row.preview)),
            )
            .when(row.unread, |line| {
                line.child(
                    div()
                        .size(px(6.0))
                        .flex_none()
                        .rounded_full()
                        .bg(look.accent),
                )
            })
            .child(
                div()
                    .flex_none()
                    .text_size(look.text_small())
                    .text_color(look.ink_secondary)
                    .child(date),
            )
            .into_any_element()
    }

    /// What stands there until the message that was turned to has arrived: its
    /// head in the place of its line, between the others.
    pub(super) fn turning(&self, cx: &mut Context<Self>) -> AnyElement {
        let model = self.model.read(cx);
        let row = model.open.and_then(|open| model.row(open));
        let Some(row) = row.cloned() else {
            return div().into_any_element();
        };
        let look = *cx.look();
        let head = v_flex()
            .relative()
            .w_full()
            // As high as a page, so that nothing below pulls the place away.
            .min_h(px(800.0))
            .gap_1()
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(one_line(&row.from)),
            )
            .child(
                div()
                    .absolute()
                    .size_full()
                    .child(self.turn.hold(&self.scroll)),
            );
        let text = v_flex()
            .w_full()
            .max_w(look.size(super::page::PAGE_WIDTH * self.zoom.factor.max(1.0)))
            .px_6()
            .pt(look.size(BAR) + px(8.0))
            .pb_8()
            .gap_5()
            .child(crate::ui::title(
                one_line(topic(&row.subject)),
                look.text_title(),
            ))
            .children(self.older(cx))
            .child(head)
            .children(self.newer(cx));
        v_flex()
            .size_full()
            .child(self.room(cx))
            .child(
                div()
                    .id("turning")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(motion::arrive(
                        h_flex().w_full().justify_center().child(text),
                        ("message", self.turn.arrived),
                    )),
            )
            .into_any_element()
    }
}
