use std::ops::Range;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use barre_core::protocol::{AccountState, MessageId, Row, View};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, ClickEvent, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Render, Role, ScrollStrategy, StatefulInteractiveElement, Styled, Subscription,
    Task, UniformListScrollHandle, Window, div, px, uniform_list,
};
use gpui_component::menu::ContextMenuExt;
use gpui_component::{h_flex, v_flex};
use jiff::tz::TimeZone;

use super::head::Search;
use super::leave::{Leaving, gap};
use super::menu::row_menu;
use super::{row, short_date};
use crate::model::Model;
use crate::theme::ActiveLook;
use crate::{motion, states};

pub struct ListPane {
    pub(crate) model: Entity<Model>,
    pub(super) search: Option<Search>,
    pub(super) focus: FocusHandle,
    scroll: UniformListScrollHandle,
    zone: TimeZone,
    /// The rows of the last frame, to see which ones left.
    before: (View, Rc<Vec<Row>>),
    leaving: Option<Leaving>,
    /// Ends the motion. Rows that scroll in later must not move.
    gap_closed: Option<Task<()>>,
    /// 0 if the list has the window, 1 beside a mail, and between while it moves.
    pub narrow: f32,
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
                this.close_gap(cx);
                cx.notify();
            }),
            before: (View::AllInboxes, Rc::default()),
            leaving: None,
            gap_closed: None,
            narrow: 0.0,
            model,
            search: None,
            focus,
            scroll: UniformListScrollHandle::new(),
            zone: TimeZone::system(),
        }
    }

    fn close_gap(&mut self, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        if Rc::ptr_eq(&model.rows, &self.before.1) {
            return;
        }
        let now = (model.view.clone(), model.rows.clone());
        let (view, before) = std::mem::replace(&mut self.before, now);
        let turn = self.leaving.as_ref().map_or(0, |leaving| leaving.turn + 1);
        self.leaving = None;
        if view != self.before.0 {
            return;
        }
        let Some((place, count)) = gap(&before, &self.before.1) else {
            return;
        };
        let Some(first) = before.get(place).cloned() else {
            return;
        };
        self.leaving = Some(Leaving {
            turn,
            place,
            count,
            first,
        });
        self.gap_closed = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(motion::SWAP).await;
            // Fails only when the window is gone.
            let _ = this.update(cx, |this, cx| {
                this.leaving = None;
                cx.notify();
            });
        }));
    }

    /// Lets a row glide into the gap, and fades the one that was there.
    fn moved(&self, place: usize, row: AnyElement, cx: &mut Context<Self>) -> AnyElement {
        let Some(leaving) = self.leaving.clone() else {
            return row;
        };
        if place < leaving.place {
            return row;
        }
        let height = row::height(cx.look());
        let id = ("glide", leaving.turn * 1000 + place % 1000);
        let row = motion::glide(div().child(row), id, height * leaving.count as f32);
        if place > leaving.place {
            return row.into_any_element();
        }
        let date = short_date(leaving.first.date, now(), &self.zone);
        let ghost = row::row(&leaving.first, date, false, (place, 1), self.narrow, cx);
        div()
            .relative()
            .child(motion::close(
                div().absolute().top_0().left_0().right_0().child(ghost),
                ("leave", leaving.turn),
            ))
            .child(row)
            .into_any_element()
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

    fn rows(
        &mut self,
        range: Range<usize>,
        _: &mut Window,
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
                let date = short_date(message.date, now, &self.zone);
                let row = row::row(
                    message,
                    date,
                    selected,
                    (place, rows.len()),
                    self.narrow,
                    cx,
                )
                // The window keeps the focus for the shortcuts. Screen readers
                // read this row in its place.
                .when(current, StatefulInteractiveElement::aria_active_descendant)
                .on_click(cx.listener(move |this, event, window, cx| {
                    this.click(id, event, window, cx);
                }))
                .debug_selector(|| format!("row-{place}"))
                .context_menu(row_menu(self.model.clone(), message))
                .into_any_element();
                self.moved(place, row, cx)
            })
            .collect()
    }

    /// Shown in place of the rows when there are none.
    fn empty(&self, cx: &mut Context<Self>) -> AnyElement {
        let look = *cx.look();
        let model = self.model.read(cx);
        let syncing = model
            .accounts
            .iter()
            .any(|account| account.state == AccountState::FirstSync);
        if !model.loaded || (syncing && !matches!(model.view, View::Search(_))) {
            return self.placeholders(cx);
        }
        let quiet = div().text_size(look.text()).text_color(look.ink_secondary);
        let place = v_flex().size_full().pt_16().items_center().gap_3();
        if matches!(model.view, View::Search(_)) {
            return place
                .child(quiet.child("Nothing found"))
                .children(self.servers(cx))
                .into_any_element();
        }
        place.child(quiet.child("No mail")).into_any_element()
    }

    /// Gray bars where rows will be.
    fn placeholders(&self, cx: &mut Context<Self>) -> AnyElement {
        let look = *cx.look();
        let bar = |width: f32| {
            div()
                .h(look.size(9.0))
                .w(gpui::relative(width))
                .rounded_full()
                .bg(look.selected)
        };
        v_flex()
            .id("loading")
            .role(Role::Group)
            .aria_label("Loading mail")
            .size_full()
            .overflow_hidden()
            .children((0..12).map(|place| {
                let long = [0.9, 0.7, 0.8][place % 3];
                h_flex()
                    .h(row::height(&look))
                    .flex_none()
                    .pl_5()
                    .pr_3()
                    .child(v_flex().flex_1().gap_2().child(bar(0.4)).child(bar(long)))
            }))
            .into_any_element()
    }
}

impl Render for ListPane {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.model.read(cx).rows.len();
        let banners = states::banners(&self.model, cx);
        let banners = (!banners.is_empty())
            .then(|| v_flex().flex_none().px_2().pb_2().gap_1().children(banners));
        v_flex()
            .size_full()
            .child(self.head(cx))
            .children(banners)
            .child(
                div()
                    .id("messages")
                    .role(Role::List)
                    .aria_label("Messages")
                    .flex_1()
                    .min_h_0()
                    .px_2()
                    .map(|place| {
                        if count == 0 {
                            return place.child(self.empty(cx));
                        }
                        place.child(
                            uniform_list("rows", count, cx.processor(Self::rows))
                                .track_scroll(&self.scroll)
                                .size_full()
                                .pb(px(12.0)),
                        )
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
    }
}
