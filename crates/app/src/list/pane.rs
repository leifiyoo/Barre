use barre_i18n::t;
use std::ops::Range;
use std::rc::Rc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use barre_core::protocol::{MessageId, Row, View};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, ClickEvent, Context, Corners, Entity, FocusHandle, Hsla, InteractiveElement,
    IntoElement, ParentElement, Render, Role, ScrollStrategy, StatefulInteractiveElement, Styled,
    Subscription, UniformListScrollHandle, Window, div, px, uniform_list,
};
use gpui_component::{h_flex, v_flex};
use jiff::tz::TimeZone;

use super::change::Moving;
use super::files::Files;
use super::head::Search;
use super::menu::row_menu;
use super::quick::quick;
use super::trail::Trail;
use super::{row, short_date, wake_date};
use crate::drag;
use crate::layout::{BAR, sheet_round};
use crate::model::Model;
use crate::states;
use crate::theme::ActiveLook;
use crate::ui::RightClick;
use crate::ui::{Fade, glide};

pub struct ListPane {
    pub(crate) model: Entity<Model>,
    pub(super) search: Option<Search>,
    pub(super) focus: FocusHandle,
    scroll: UniformListScrollHandle,
    /// When the user asked for new mail the last time.
    pub(crate) asked: Option<Instant>,
    pub(super) zone: TimeZone,
    /// The rows of the last frame, to see which ones left.
    pub(super) before: (View, Rc<Vec<Row>>),
    pub(super) moving: Moving,
    /// The row under the pointer offers what is done most.
    pointed: Option<MessageId>,
    trail: Trail,
    /// 0 if the list has the window, 1 beside a mail, and between while it moves.
    pub narrow: f32,
    /// Of the list, for text of the normal size. The line above it gives way to it.
    pub width: f32,
    /// What is behind the list, for its soft edges.
    pub under: Hsla,
    /// The field and the choice above the list of files.
    pub(super) files: Option<Files>,
    _model: Subscription,
}

/// Seconds since 1970.
pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| i64::try_from(time.as_secs()).unwrap_or(0))
}

impl ListPane {
    pub fn new(model: Entity<Model>, focus: FocusHandle, cx: &mut Context<Self>) -> Self {
        Self {
            _model: cx.observe(&model, |this, _, cx| {
                this.follow_change(cx);
                this.forget_files(cx);
                cx.notify();
            }),
            before: (View::AllInboxes, Rc::default()),
            moving: Moving::default(),
            pointed: None,
            trail: Trail::default(),
            narrow: 0.0,
            width: f32::MAX,
            under: cx.look().canvas,
            files: None,
            model,
            search: None,
            focus,
            scroll: UniformListScrollHandle::new(),
            asked: None,
            zone: TimeZone::system(),
        }
    }

    /// Opens the next or the previous message.
    pub fn step(&mut self, down: bool, cx: &mut Context<Self>) {
        let place = self.model.update(cx, |model, cx| {
            let rows = model.rows.clone();
            let place = if down {
                model.selection.next(&rows)
            } else {
                model.selection.prev(&rows)
            }?;
            model.open(rows.get(place)?.id);
            cx.notify();
            Some(place)
        });
        if let Some(place) = place {
            self.scroll.scroll_to_item(place, ScrollStrategy::Nearest);
        }
    }

    /// Marks one more row, or one less on the way back.
    pub fn extend(&mut self, down: bool, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        let place = model.selection.beside(down, &model.rows);
        if let Some(id) = model.rows.get(place).map(|row| row.id) {
            self.mark(id, true, cx);
            self.scroll.scroll_to_item(place, ScrollStrategy::Nearest);
        }
    }

    /// Looks for new mail in all accounts.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.model.update(cx, |model, cx| {
            model.refresh();
            cx.notify();
        });
        self.asked = Some(Instant::now());
        cx.notify();
    }

    pub fn mark_all(&mut self, cx: &mut Context<Self>) {
        self.model.update(cx, |model, cx| {
            model.mark_all();
            cx.notify();
        });
    }

    fn click(
        &mut self,
        id: MessageId,
        event: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus, cx);
        let keys = event.modifiers();
        if keys.shift || keys.secondary(cx) {
            return self.mark(id, keys.shift, cx);
        }
        self.model.update(cx, |model, cx| {
            model.open(id);
            cx.notify();
        });
    }

    /// Marks one more row, or with `range` all up to it.
    pub fn mark(&mut self, id: MessageId, range: bool, cx: &mut Context<Self>) {
        self.model.update(cx, |model, cx| {
            model.mark(id, range);
            cx.notify();
        });
    }

    fn point(&mut self, id: MessageId, place: usize, over: bool, cx: &mut Context<Self>) {
        self.trail.point(place, over, Instant::now());
        // The next row may have the pointer before this one lost it.
        if over {
            self.pointed = Some(id);
        } else if self.pointed == Some(id) {
            self.pointed = None;
        }
        cx.notify();
    }

    fn rows(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let rows = self.model.read(cx).rows.clone();
        let now = now();
        range
            .filter_map(|place| Some((place, rows.get(place)?)))
            .map(|(place, message)| {
                let id = message.id;
                let selected = self.model.read(cx).selection.contains(id);
                let current = self.model.read(cx).selection.is_current(id);
                let date = match message.wakes {
                    Some(wakes) => wake_date(wakes, now, &self.zone),
                    None => short_date(message.date, now, &self.zone),
                };
                let row = row::row(
                    message,
                    date,
                    selected,
                    (place, rows.len()),
                    self.narrow,
                    window,
                    cx,
                )
                .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                    this.point(id, place, *over, cx);
                }))
                .when(self.pointed == Some(id), |row| {
                    row.child(quick(&self.model, message, selected, cx))
                })
                // The window keeps the focus for the shortcuts. Screen readers
                // read this row in its place.
                .when(current, StatefulInteractiveElement::aria_active_descendant)
                .on_click(cx.listener(move |this, event, window, cx| {
                    this.click(id, event, window, cx);
                }))
                .debug_selector(|| format!("row-{place}"));
                let row = drag::carry(row, &self.model, id, cx)
                    .right_click(row_menu(self.model.clone(), message))
                    .into_any_element();
                // Behind the row, so that nothing of it is dimmed.
                let behind = (!selected).then(|| self.trail.behind(place, cx.look()));
                let row = div().relative().children(behind.flatten()).child(row);
                self.moved(place, row.into_any_element(), window, cx)
            })
            .collect()
    }
}

impl Render for ListPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.model.read(cx).view == View::Attachments {
            return self.files_pane(window, cx);
        }
        let scroll = self.scroll.0.borrow().base_handle.clone();
        let count = self.model.read(cx).rows.len();
        let banners = states::banners(&self.model, cx);
        let bar = cx.look().size(BAR);
        // The rows go through below the bar. Banners stay where they are, and so does
        // what comes after them.
        let floats = banners.is_empty();
        let banners = (!floats).then(|| {
            v_flex()
                .flex_none()
                .px_2()
                .pt(bar)
                .pb_2()
                .gap_1()
                .children(banners)
        });
        v_flex()
            .size_full()
            .relative()
            .children(banners)
            .child(
                div()
                    .id("messages")
                    .role(Role::List)
                    .aria_label(t("Messages"))
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .px_2()
                    .map(|place| {
                        if count == 0 {
                            return place.pt(bar).child(self.empty(cx));
                        }
                        place
                            .child(
                                uniform_list("rows", count, cx.processor(Self::rows))
                                    .track_scroll(&self.scroll)
                                    .size_full()
                                    .when(floats, |rows| rows.pt(bar))
                                    .pb(px(12.0)),
                            )
                            .child(glide("list-glide", &scroll).fade({
                                let fade = Fade::into_color(self.under)
                                    .corners(Corners::all(sheet_round()));
                                // Below the floating bar the rows end.
                                match floats {
                                    true => fade.under_bar(bar),
                                    false => fade,
                                }
                            }))
                    }),
            )
            .when(count > 0, |pane| {
                pane.children(self.servers(cx).map(|servers| {
                    h_flex()
                        .flex_none()
                        .justify_center()
                        .px_4()
                        .py_2()
                        .child(servers)
                }))
            })
            .child(self.head(cx))
            .into_any_element()
    }
}
