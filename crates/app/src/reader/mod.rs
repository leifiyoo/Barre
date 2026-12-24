//! The open message in the right pane.

mod attachments;
mod banner;
mod blocks;
mod conversation;
mod header;
mod leaving;
mod links;
mod menu;
#[cfg(test)]
mod menu_tests;
mod page;
#[cfg(test)]
mod page_tests;
#[cfg(test)]
mod preview_tests;
mod previews;
mod reply;
mod spans;
#[cfg(test)]
pub(crate) mod tests;

use barre_core::protocol::{Flag, MessageId, PageSize};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render, Role,
    ScrollHandle, StatefulInteractiveElement, Styled, Subscription, Task, Window, div,
};
use gpui_component::menu::ContextMenuExt;
use gpui_component::scroll::ScrollableElement;
use gpui_component::{Icon, h_flex, v_flex};

use crate::model::Model;
use crate::motion;
use crate::theme::{ActiveLook, IconName};
use menu::Pointed;

/// Longer lines are hard to follow.
pub const TEXT_WIDTH: f32 = 680.0;

pub use attachments::size_label;
pub use links::{click as click_link, open_link};

pub struct ReaderPane {
    model: Entity<Model>,
    scroll: ScrollHandle,
    /// The message the pane showed last, to notice a new one.
    shown: Option<MessageId>,
    /// The last size that the engine was told.
    page_size: Option<PageSize>,
    /// All older messages of the conversation are listed.
    all_older: bool,
    /// Runs while an unread message is open. Another message replaces it.
    mark_read: Option<Task<()>>,
    /// The dialog that asks where to save a file.
    saving: Option<Task<()>>,
    /// The link or file under the pointer.
    pointed: Pointed,
    /// The answer is being written below the message.
    pub answering: bool,
    _model: Subscription,
}

/// The large words on the empty sheet and the line below them.
fn unread_words(unread: u32) -> (String, &'static str) {
    match unread {
        0 => ("All read".to_owned(), "Nothing is waiting for you."),
        1 => ("1".to_owned(), "unread mail"),
        count => (count.to_string(), "unread mails"),
    }
}

impl ReaderPane {
    pub fn new(model: Entity<Model>, cx: &mut Context<Self>) -> Self {
        Self {
            _model: cx.observe(&model, |this, _, cx| {
                this.follow(cx);
                cx.notify();
            }),
            model,
            scroll: ScrollHandle::new(),
            shown: None,
            page_size: None,
            all_older: false,
            mark_read: None,
            saving: None,
            pointed: Pointed::default(),
            answering: false,
        }
    }

    /// Starts over when another message was opened.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let model = self.model.read(cx);
        if model.opened.is_none() {
            self.shown = None;
            self.mark_read = None;
            return;
        }
        if model.open == self.shown {
            return;
        }
        self.shown = model.open;
        self.scroll = ScrollHandle::new();
        self.all_older = false;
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

    fn nothing_open(&self, cx: &Context<Self>) -> AnyElement {
        let look = cx.look();
        let count = self.model.read(cx).selection.len();
        v_flex()
            .size_full()
            .child(self.room(cx))
            .child(
                h_flex()
                    .flex_1()
                    .justify_center()
                    .text_size(look.text())
                    .text_color(look.ink_secondary)
                    .map(|pane| match count {
                        0 | 1 => pane.child(self.waiting(cx)),
                        _ => pane.child(format!("{count} selected")),
                    }),
            )
            .into_any_element()
    }

    /// What the user came for: how much is unread.
    fn waiting(&self, cx: &Context<Self>) -> AnyElement {
        let look = cx.look();
        let model = self.model.read(cx);
        let unread = model.unread();
        // Without any mail nobody knows yet.
        if model.rows.is_empty() {
            return Icon::new(IconName::Mark)
                .size(look.size(32.0))
                .text_color(look.selected)
                .into_any_element();
        }
        let (hero, words) = unread_words(unread);
        let size = if unread == 0 { 40.0 } else { 72.0 };
        v_flex()
            .id("waiting")
            .role(gpui::Role::Status)
            .aria_label(format!("{hero} {words}"))
            .items_center()
            // The middle for the eye is above the middle of the sheet.
            .pb(look.size(96.0))
            .child(
                crate::ui::title(hero, look.size(size))
                    .line_height(gpui::relative(1.1))
                    .text_color(look.ink),
            )
            .child(div().text_size(look.size(17.0)).child(words))
            .into_any_element()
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
            return self.nothing_open(cx);
        };
        let page = self.page(&opened, cx);
        let width = match page {
            Some(_) => page::PAGE_WIDTH,
            None => TEXT_WIDTH,
        };
        let text = v_flex()
            .w_full()
            .max_w(cx.look().size(width))
            .px_6()
            .pt_2()
            .pb_8()
            .gap_5()
            .child(self.subject(&opened, cx))
            .children(self.older(cx))
            .child(self.header(&opened, window, cx))
            .children(self.banners(&opened, cx))
            .map(|text| match page {
                Some(page) => text.child(page),
                None => text.child(self.body(&opened, window, cx)),
            })
            .children(self.attachments(&opened, cx))
            .children(self.newer(cx));
        v_flex()
            .size_full()
            .child(self.room(cx))
            .child(self.toolbar(&opened, window, cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id("message")
                            .role(Role::Article)
                            .aria_label(opened.message.headers.subject.clone())
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .child(motion::swap(
                                h_flex().w_full().justify_center().child(text),
                                ("message", self.shown.map_or(0, |id| id.0 as u64)),
                            ))
                            .context_menu(self.message_menu(&opened, cx)),
                    )
                    .vertical_scrollbar(&self.scroll),
            )
            .children(self.reply_line(&opened, width, cx))
            .into_any_element()
    }
}
