use gpui::prelude::FluentBuilder;
use gpui::{
    Context, Entity, ExternalPaths, FontWeight, InteractiveElement, IntoElement, ParentElement,
    Render, Role, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::input::{Input, InputState, Textarea};
use gpui_component::menu::{DropdownMenu, PopupMenuItem};
use gpui_component::{Disableable, Icon, Sizable, h_flex, v_flex};

use super::marks::Mark;
use super::{Composer, Phase};
use crate::keys;
use crate::layout::BAR;
use crate::list::one_line;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{icon_button, primary_button};

/// The text never gets lower than this.
const TEXT_HEIGHT: f32 = 96.0;

impl Composer {
    /// A label with its field.
    fn row(&self, label: &'static str, cx: &Context<Self>) -> gpui::Div {
        let look = cx.look();
        h_flex()
            .w_full()
            .min_h(look.size(36.0))
            .border_b_1()
            .border_color(look.hairline)
            .child(
                div()
                    .w(look.size(64.0))
                    .flex_none()
                    .text_color(look.ink_secondary)
                    .child(label),
            )
    }

    fn input(&self, label: &'static str, field: &Entity<InputState>) -> impl IntoElement + use<> {
        div()
            .flex_1()
            .min_w_0()
            .child(Input::new(field).appearance(false).aria_label(label).px_0())
    }

    /// Shown only if there is a choice.
    fn sender_row(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        if self.own.len() < 2 && !self.from.email.is_empty() {
            return None;
        }
        let this = cx.entity().downgrade();
        let own = self.own.clone();
        let button = Button::new("from")
            .ghost()
            .small()
            .label(match self.from.email.is_empty() {
                true => "Choose".to_owned(),
                false => self.from.email.clone(),
            })
            .dropdown_caret(true)
            .accessibility_label(format!("From {}", self.from.email))
            .ml(px(-8.0));
        let menu = button.dropdown_menu(move |menu, _, _| {
            own.iter().fold(menu, |menu, address| {
                let (this, address) = (this.clone(), address.clone());
                menu.item(
                    PopupMenuItem::new(address.email.clone()).on_click(move |_, _, cx| {
                        // Fails only when the composer is gone.
                        let _ = this.update(cx, |this, cx| {
                            this.from = address.clone();
                            this.save_soon(cx);
                            cx.notify();
                        });
                    }),
                )
            })
        });
        Some(self.row("From", cx).child(menu))
    }

    fn send_button(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let button = primary_button("send", "Send")
            .min_w(cx.look().size(80.0))
            .on_click(cx.listener(|this, _, _, cx| this.send(cx)));
        match self.phase {
            Phase::Writing => button,
            Phase::Sending(_) => button.loading(true),
            Phase::Sent => button
                .icon(Icon::new(IconName::Check))
                .label("Sent")
                .disabled(true),
        }
    }
}

impl Render for Composer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
        let copies = self.copies;
        let title = match self.subject.read(cx).value().trim() {
            "" => "New mail".to_owned(),
            subject => one_line(subject),
        };
        let to = self
            .row("To", cx)
            .child(self.input("To", &self.to))
            .when(!copies, |row| {
                row.child(
                    Button::new("copies")
                        .ghost()
                        .small()
                        .label("Cc")
                        .accessibility_label("Add Cc and Bcc")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.copies = true;
                            this.cc.update(cx, |cc, cx| cc.focus(window, cx));
                            cx.notify();
                        })),
                )
            });
        let [cc, bcc] = [("Cc", &self.cc), ("Bcc", &self.bcc)].map(|(label, field)| {
            let row = self.row(label, cx).child(self.input(label, field));
            self.with_people(row, field, cx)
        });
        let fields = v_flex()
            .w_full()
            .text_size(look.text())
            .children(self.sender_row(cx))
            .child(self.with_people(to, &self.to, cx))
            .when(copies, |fields| fields.child(cc).child(bcc))
            .child(
                self.row("Subject", cx)
                    .child(self.input("Subject", &self.subject)),
            );
        let error = self.error.clone().map(|error| {
            div()
                .id("error")
                .role(Role::Alert)
                .aria_label(error.clone())
                .text_size(look.text())
                .text_color(look.negative)
                .child(error)
        });
        let actions = h_flex()
            .w_full()
            .flex_none()
            .justify_between()
            .child(
                h_flex()
                    .ml(px(-6.0))
                    .gap_2()
                    .child(
                        icon_button("attach", IconName::Paperclip, "Attach files")
                            .on_click(cx.listener(|this, _, _, cx| this.choose_files(cx))),
                    )
                    .child(self.mark_buttons(cx)),
            )
            .debug_selector(|| "composer-actions".into())
            .child(self.send_button(cx));
        v_flex()
            .key_context("Composer")
            .on_action(cx.listener(|this, _: &keys::Send, _, cx| this.send(cx)))
            .on_action(cx.listener(|this, _: &keys::Close, _, cx| this.close(cx)))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                this.attach(paths.paths().to_vec(), cx);
            }))
            .drag_over::<ExternalPaths>(move |pane, _, _, _| pane.bg(look.hover))
            .size_full()
            .items_center()
            .child(
                h_flex()
                    .w_full()
                    .h(look.size(BAR))
                    .flex_none()
                    .pl_4()
                    .pr_3()
                    .gap_2()
                    .border_b_1()
                    .border_color(look.hairline)
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(look.text_body())
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .child(
                        icon_button("close-composer", IconName::Close, "Close")
                            .on_click(cx.listener(|this, _, _, cx| this.close(cx))),
                    ),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .max_w(look.size(crate::reader::TEXT_WIDTH))
                    .pb_6()
                    .gap_3()
                    .child(
                        // With large text or many files this is higher than a
                        // small window. "Send" stays in place below it.
                        v_flex()
                            .id("composer-content")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .px_6()
                            .pt_3()
                            .gap_3()
                            .child(fields.flex_none())
                            .child(
                                // The text field keeps 10 px to itself. This
                                // lines it up with the labels.
                                div()
                                    .debug_selector(|| "composer-text".into())
                                    .key_context("MailText")
                                    .on_action(cx.listener(|this, _: &keys::Bold, window, cx| {
                                        this.mark(Mark::Bold, window, cx);
                                    }))
                                    .on_action(cx.listener(|this, _: &keys::Italic, window, cx| {
                                        this.mark(Mark::Italic, window, cx);
                                    }))
                                    .flex_1()
                                    .min_h(look.size(TEXT_HEIGHT))
                                    .mx(px(-10.0))
                                    .child(
                                        Textarea::new(&self.text)
                                            .appearance(false)
                                            .aria_label("Message")
                                            .h_full()
                                            .px_0()
                                            .text_size(look.text_body()),
                                    ),
                            )
                            .children(self.file_rows(cx))
                            .children(error),
                    )
                    .child(actions.px_6()),
            )
    }
}
