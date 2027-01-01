//! The open message in the right pane.

mod all;
#[cfg(test)]
mod all_tests;
mod attachments;
mod banner;
mod blocks;
mod conversation;
mod elsewhere;
mod find;
#[cfg(test)]
mod find_tests;
mod head_text;
mod header;
mod invite;
mod leaving;
mod links;
mod marked;
mod matches;
mod menu;
#[cfg(test)]
mod menu_tests;
mod muting;
mod page;
#[cfg(test)]
mod page_tests;
mod page_text;
#[cfg(test)]
mod preview_tests;
mod previews;
mod print;
mod print_preview;
mod quoted;
#[cfg(test)]
mod quoted_tests;
mod reply;
mod save_all;
mod save_mail;
mod spans;
mod summary;
#[cfg(test)]
mod summary_tests;
#[cfg(test)]
pub(crate) mod tests;
mod turn;
#[cfg(test)]
mod turn_tests;
mod zoom;

use barre_i18n::t;
use std::time::Duration;

use barre_core::protocol::{Flag, MessageId, PageSize};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, Context, Corners, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    Role, ScrollHandle, StatefulInteractiveElement, Styled, Subscription, Task, Window, div, px,
};
use gpui_component::scroll::ScrollableElement;
use gpui_component::{h_flex, v_flex};

use crate::layout::{BAR, sheet_round};
use crate::model::Model;
use crate::motion;
use crate::theme::ActiveLook;
use crate::ui::{Fade, glide};
use crate::ui::{RightClick, primary_button};
use menu::Pointed;
use page_text::PageText;

/// Longer lines are hard to follow.
pub const TEXT_WIDTH: f32 = 680.0;
/// A message that takes longer is said to be loading.
const SLOW: Duration = Duration::from_secs(1);

pub use attachments::size_label;
pub use leaving::{leave, leave_label};
pub use links::{click as click_link, open_link};
pub(crate) use previews::show_large;

pub struct ReaderPane {
    model: Entity<Model>,
    scroll: ScrollHandle,
    /// The message the pane showed last, to notice a new one.
    shown: Option<MessageId>,
    /// The room for a page.
    page_size: Option<PageSize>,
    /// The last size that the engine was told, with the zoom in it.
    drawn_size: Option<PageSize>,
    /// The text on the page that is shown, for marking.
    page_text: Option<PageText>,
    /// All older messages of the conversation are listed.
    all_older: bool,
    /// The quoted mail below the open one is shown.
    quote_open: bool,
    /// Where the conversation stands.
    turn: turn::Turn,
    /// Runs while an unread message is open. Another message replaces it.
    mark_read: Option<Task<()>>,
    /// The login code of the open message was copied.
    copied: bool,
    /// The dialog that asks where to save a file.
    saving: Option<Task<()>>,
    /// The invitation that was answered last, and what was said.
    answered: Option<(MessageId, &'static str)>,
    /// Keeps repeated clicks from sending another reply before the first is queued.
    invite_reply: Option<Task<()>>,
    /// Waits for the pictures of the message and then for the print dialog.
    printing: Option<Task<()>>,
    /// The link or file under the pointer.
    pointed: Pointed,
    /// Where the user asks about the summary.
    question: Option<summary::Field>,
    /// The open mail once it was summed up, so that it is asked about only once
    /// each time it is opened.
    summed_up: Option<MessageId>,
    /// The answer is being written below the message.
    pub answering: bool,
    zoom: zoom::Zoom,
    /// Moves a page that is larger than its place to the side.
    sideways: ScrollHandle,
    /// Looks for a word in the open message.
    find: Option<find::Find>,
    /// The whole message is marked.
    all: all::All,
    /// The message that is on its way, and since when that is said.
    awaited: Option<MessageId>,
    waiting: Option<Task<()>>,
    slow: bool,
    _model: Subscription,
}

impl ReaderPane {
    pub fn new(model: Entity<Model>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            _model: cx.observe_in(&model, window, |this, _, window, cx| {
                this.follow(cx);
                this.summarize_opened(window, cx);
                cx.notify();
            }),
            model,
            scroll: ScrollHandle::new(),
            shown: None,
            page_size: None,
            drawn_size: None,
            page_text: None,
            all_older: false,
            quote_open: false,
            turn: turn::Turn::default(),
            mark_read: None,
            copied: false,
            saving: None,
            answered: None,
            invite_reply: None,
            printing: None,
            pointed: Pointed::default(),
            question: None,
            summed_up: None,
            answering: false,
            zoom: zoom::Zoom::default(),
            sideways: ScrollHandle::new(),
            find: None,
            all: all::All::default(),
            awaited: None,
            waiting: None,
            slow: false,
        }
    }

    /// Starts over when another message was opened.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        if self.summed_up != model.open {
            self.summed_up = None;
        }
        if model.opened.is_none() {
            let waited_for = model.open.filter(|_| model.not_opened.is_none());
            if self.awaited != waited_for {
                self.awaited = waited_for;
                self.slow = false;
                self.waiting = waited_for.map(|_| {
                    cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(SLOW).await;
                        // Fails only when the window is gone.
                        let _ = this.update(cx, |this, cx| {
                            this.slow = true;
                            cx.notify();
                        });
                    })
                });
            }
            self.shown = None;
            self.mark_read = None;
            // Nothing of the mail may stay while the app is locked.
            self.printing = None;
            // They hold parts of the mail.
            self.page_text = None;
            self.question = None;
            self.find = None;
            self.all.clear();
            self.copied = false;
            self.pointed.point(None);
            return;
        }
        self.awaited = None;
        self.waiting = None;
        self.slow = false;
        if model.open == self.shown {
            return;
        }
        self.shown = model.open;
        // Turning within the conversation leaves everything in its place.
        if !self.turn.to(model.open) {
            self.turn.start_over(model.open);
            self.scroll = ScrollHandle::new();
            self.all_older = false;
        }
        self.quote_open = false;
        self.page_text = None;
        self.question = None;
        self.find = None;
        self.all.clear();
        self.sideways = ScrollHandle::new();
        self.copied = false;
        self.pointed.point(None);
        let unread = model
            .open
            // Without a line nobody knows, and marking it again does no harm.
            .filter(|id| model.row(*id).is_none_or(|row| row.unread));
        self.mark_read = unread
            .zip(model.settings.mark_read.delay())
            .map(|(id, delay)| {
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(delay).await;
                    // Fails only when the window is gone.
                    let _ = this.update(cx, |this, cx| {
                        this.model.update(cx, |model, cx| {
                            model.set(vec![id], Flag::Seen, true);
                            cx.notify();
                        });
                    });
                })
            });
    }

    /// Moves the open mail by most of its height.
    pub fn turn_page(&mut self, down: bool, cx: &mut Context<Self>) {
        let step = self.scroll.bounds().size.height * 0.9;
        let most = self.scroll.max_offset().y;
        let mut offset = self.scroll.offset();
        offset.y = match down {
            true => (offset.y - step).max(-most),
            false => (offset.y + step).min(px(0.0)),
        };
        self.scroll.set_offset(offset);
        cx.notify();
    }

    /// The list has the window then. This lies beside it and only measures.
    fn nothing_open(&self, cx: &Context<Self>) -> AnyElement {
        self.room(cx).into_any_element()
    }

    /// Said where the message would be, so that the page is never just empty.
    fn not_here(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let model = self.model.read(cx);
        let reason = model.not_opened.clone();
        // Within a conversation the other messages stay in sight instead.
        let waits =
            reason.is_none() && self.slow && model.open.is_some() && !self.turn.to(model.open);
        let look = *cx.look();
        let text = match waits {
            true => t("Loading this message…").to_owned(),
            false => reason.clone()?,
        };
        let again = reason.is_some().then(|| {
            primary_button("open-again", t("Try again")).on_click(cx.listener(|this, _, _, cx| {
                this.model.update(cx, |model, cx| {
                    model.open_again();
                    cx.notify();
                });
            }))
        });
        let said = v_flex()
            .debug_selector(|| "not-here".into())
            .items_center()
            .gap_3()
            .px_6()
            .pt(look.size(BAR) * 3.0)
            .text_size(look.text())
            .text_color(look.ink_secondary)
            .child(div().max_w(look.size(420.0)).text_center().child(text))
            .children(again);
        Some(
            v_flex()
                .size_full()
                .child(self.room(cx))
                .child(said)
                .into_any_element(),
        )
    }

    /// Empty, and as wide as a page.
    fn room(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        h_flex().w_full().flex_none().justify_center().child(
            div()
                .w_full()
                .max_w(cx.look().size(page::PAGE_WIDTH))
                .px_6()
                .child(self.ruler(cx)),
        )
    }
}

impl Render for ReaderPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(opened) = self.model.read(cx).opened.clone() else {
            if let Some(said) = self.not_here(cx) {
                return said;
            }
            // Between two messages of a conversation the others stay.
            return match self.turn.to(self.model.read(cx).open) {
                true => self.turning(cx),
                false => self.nothing_open(cx),
            };
        };
        // The mail below counts anew.
        if let Some(find) = &self.find {
            find.total.set(0);
        }
        let page = self.page(&opened, window, cx);
        // In a conversation the width stays, whatever each message looks like. A draft
        // does not count: the answer is saved while it is written, and the mail above
        // it must not move then.
        let conversation = &self.model.read(cx).conversation;
        let mails = conversation.iter().filter(|row| !row.draft).count();
        let width = match page {
            None if mails < 2 => TEXT_WIDTH,
            _ => page::PAGE_WIDTH,
        };
        // A larger mail takes more of a wide window.
        let width = width * self.zoom.factor.max(1.0);
        let text = v_flex()
            .w_full()
            .max_w(cx.look().size(width))
            .px_6()
            // The bar floats over it.
            .pt(cx.look().size(BAR) + px(8.0))
            .pb_8()
            .gap_5()
            .child(self.subject(&opened, cx))
            .children(self.older(cx))
            .child(
                div()
                    .debug_selector(|| "open-head".into())
                    .relative()
                    .w_full()
                    .child(self.header(&opened, window, cx))
                    .child(self.turn.hold(&self.scroll)),
            )
            .children(self.summary(cx))
            .children(self.banners(&opened, cx))
            .children(self.invite(&opened, cx))
            .map(|text| match page {
                Some(page) => text.child(page),
                None => text.child(self.body(&opened, window, cx)),
            })
            .children(self.attachments(&opened, cx))
            .children(self.newer(cx));
        v_flex()
            .size_full()
            .relative()
            .child(self.room(cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    // First, so that it sees the wheel before the mail scrolls.
                    .child(self.zoom_wheel(cx))
                    .child(
                        div()
                            .id("message")
                            .role(Role::Article)
                            .aria_label(opened.message.headers.subject.clone())
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .child(motion::arrive(
                                h_flex().w_full().justify_center().child(text),
                                ("message", self.turn.arrived),
                            ))
                            .right_click(self.message_menu(opened.clone(), cx)),
                    )
                    .relative()
                    .child(glide("mail-glide", &self.scroll).fade({
                        let round = sheet_round();
                        Fade::into_color(cx.look().canvas)
                            .corners(Corners {
                                top_left: round,
                                top_right: round,
                                ..Corners::default()
                            })
                            // The buttons float over the mail.
                            .under_bar(cx.look().size(BAR))
                    }))
                    .vertical_scrollbar(&self.scroll),
            )
            .child(self.toolbar(&opened, window, cx))
            .children(self.find_bar(cx))
            .children(self.all_marked())
            .into_any_element()
    }
}
