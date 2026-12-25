use gpui::prelude::FluentBuilder;
use gpui::{
    Context, Entity, ExternalPaths, FontWeight, InteractiveElement, IntoElement, ParentElement,
    Render, Role, StatefulInteractiveElement, Styled, Window, div, px, relative,
};
use gpui_component::button::{Button, ButtonVariants};
use gpui_component::input::{Input, InputState, Paste, Textarea};
use gpui_component::{Disableable, Icon, Sizable, h_flex, v_flex};

use super::marks::Mark;
use super::{Composer, Phase};
use crate::keys;
use crate::layout::BAR;
use crate::theme::{ActiveLook, IconName};
use crate::ui::{area_menu, field_menu};
use crate::ui::{dropdown, icon_button, menu_item, primary_button};

/// The room for the names of the fields. The people to choose from start there.
pub(super) const LABEL: f32 = 52.0;
/// The text never gets lower than this.
const TEXT_HEIGHT: f32 = 96.0;

impl Composer {
    /// A label with its field.
    fn row(&self, label: &'static str, cx: &Context<Self>) -> gpui::Div {
        let look = cx.look();
        h_flex().w_full().min_h(look.size(32.0)).child(
            div()
                .w(look.size(LABEL))
                .flex_none()
                .text_color(look.ink_secondary)
                .child(label),
        )
    }

    fn input(&self, label: &'static str, field: &Entity<InputState>) -> impl IntoElement + use<> {
        div().flex_1().min_w_0().child(
            Input::new(field)
                .context_menu(field_menu(field))
                .appearance(false)
                .aria_label(label)
                .px_0(),
        )
    }

    /// Shown if there is a choice, and always on an answer, which goes out from
    /// the address that got the mail.
    fn sender_row(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let choice = self.own.len() > 1;
        if !choice && !self.from.email.is_empty() {
            let address = div().flex_1().min_w_0().truncate();
            let row = self.row("From", cx);
            return self
                .small
                .then(|| row.child(address.child(self.from.email.clone())));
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
        let menu = dropdown("from", button, gpui::Anchor::TopLeft, move |menu, _, _| {
            own.iter().fold(menu, |menu, address| {
                let (this, address) = (this.clone(), address.clone());
                menu.item(
                    menu_item(address.email.clone(), None).on_click(move |_, _, cx| {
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
        let (send, sent) = match (&self.plan, self.start.mail.at) {
            (_, Some(_)) => ("Schedule", "Scheduled"),
            (Some(_), None) => ("Schedule", "Sent"),
            (None, None) => ("Send", "Sent"),
        };
        let button = primary_button("send", send)
            .min_w(cx.look().size(80.0))
            .on_click(cx.listener(|this, _, _, cx| this.send(cx)));
        match self.phase {
            Phase::Writing => button,
            Phase::Sending(_) => button.loading(true),
            Phase::Sent => button
                .icon(Icon::new(IconName::Check))
                .label(sent)
                .disabled(true),
        }
    }

    /// Whom the mail goes to, and the way to Cc and Bcc.
    pub(super) fn people_rows(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let look = *cx.look();
        let copies = self.copies;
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
                        // Lines the word up with the text below it.
                        .mr(px(-8.0))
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
        v_flex()
            .w_full()
            .text_size(look.text())
            .children(self.sender_row(cx))
            .child(self.with_people(to, &self.to, cx))
            .when(copies, |fields| fields.child(cc).child(bcc))
    }

    pub(super) fn error_line(&self, cx: &Context<Self>) -> Option<impl IntoElement + use<>> {
        let look = *cx.look();
        self.error.clone().map(|error| {
            div()
                .id("error")
                .role(Role::Alert)
                .aria_label(error.clone())
                .text_size(look.text())
                .text_color(look.negative)
                .child(error)
        })
    }

    pub(super) fn actions(&self, cx: &mut Context<Self>) -> gpui::Div {
        let look = *cx.look();
        h_flex()
            .w_full()
            .flex_none()
            .flex_wrap()
            .justify_between()
            .gap_y_2()
            .child(
                h_flex()
                    .ml(px(-6.0))
                    .gap_1()
                    .child(
                        icon_button("attach", IconName::Plus, "Attach files")
                            .text_color(look.ink_secondary)
                            .on_click(cx.listener(|this, _, _, cx| this.choose_files(cx))),
                    )
                    .child(self.mark_buttons(cx))
                    .children(self.help_button(cx)),
            )
            .debug_selector(|| "composer-actions".into())
            .child(
                h_flex()
                    // Stays at the right when it has a line of its own.
                    .ml_auto()
                    .gap_1()
                    .child(self.options_button(cx))
                    .child(self.send_button(cx)),
            )
    }

    /// The text field with its keys. It keeps 10 px to itself, so this lines it up
    /// with the labels.
    pub(super) fn text_field(&self, cx: &mut Context<Self>) -> gpui::Div {
        let look = *cx.look();
        self.with_snippets(div(), cx)
            .debug_selector(|| "composer-text".into())
            .key_context("MailText")
            .on_action(cx.listener(|this, _: &keys::Bold, window, cx| {
                this.mark(Mark::Bold, window, cx);
            }))
            .on_action(cx.listener(|this, _: &keys::Italic, window, cx| {
                this.mark(Mark::Italic, window, cx);
            }))
            .mx(px(-10.0))
            .child(
                Textarea::new(&self.text)
                    .context_menu(area_menu(&self.text))
                    .appearance(false)
                    .aria_label("Message")
                    .map(|field| match self.small {
                        true => field,
                        false => field.h_full(),
                    })
                    .px_0()
                    .text_size(look.text_body())
                    .line_height(relative(1.5)),
            )
    }

    /// Fills the sheet.
    fn full(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let look = *cx.look();
        let fields = v_flex()
            .w_full()
            .child(self.people_rows(cx))
            // As large as it will be for whoever gets it.
            .child(
                div().debug_selector(|| "composer-subject".into()).child(
                    Input::new(&self.subject)
                        .context_menu(field_menu(&self.subject))
                        .appearance(false)
                        .aria_label("Subject")
                        .px_0()
                        .mt_4()
                        .h(look.size(40.0))
                        .text_size(look.text_title())
                        .line_height(look.size(36.0))
                        .font_family(crate::theme::fonts::DISPLAY)
                        .font_weight(FontWeight::SEMIBOLD),
                ),
            )
            // Shows where the text begins.
            .child(div().w_full().h(px(1.0)).mt_3().bg(look.hairline));
        v_flex()
            .size_full()
            .items_center()
            .child(
                h_flex()
                    .w_full()
                    .h(look.size(BAR))
                    .flex_none()
                    .px_3()
                    .justify_end()
                    .child(self.close_button(cx)),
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
                            .pt_2()
                            .gap_3()
                            .child(fields.flex_none())
                            .child(self.text_field(cx).flex_1().min_h(look.size(TEXT_HEIGHT)))
                            .children(self.original_button(cx))
                            .children(self.file_rows(cx))
                            .children(self.error_line(cx))
                            .children(self.remind_row(cx)),
                    )
                    .children(
                        self.snippet_list(cx)
                            .map(|list| div().w_full().flex_none().px_6().child(list)),
                    )
                    .children(
                        self.plan_row(cx)
                            .map(|row| div().w_full().flex_none().px_6().child(row)),
                    )
                    .children(
                        self.help_panel(cx)
                            .map(|panel| div().w_full().flex_none().px_6().child(panel)),
                    )
                    .child(self.actions(cx).px_6()),
            )
    }

    /// "Discard draft" and "Close", which keeps it.
    pub(super) fn close_button(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let ink = cx.look().ink_secondary;
        let discard = icon_button("discard-draft", IconName::Trash, "Discard draft")
            .text_color(ink)
            .on_click(cx.listener(|this, _, _, cx| this.ask_discard(cx)));
        let close = icon_button("close-composer", IconName::Close, "Close")
            .text_color(ink)
            .on_click(cx.listener(|this, _, _, cx| this.close(cx)));
        h_flex().flex_none().child(discard).child(close)
    }
}

impl Render for Composer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
        let small = self.small;
        div()
            .key_context("Composer")
            .on_action(cx.listener(|this, _: &keys::Send, _, cx| this.send(cx)))
            .capture_action(cx.listener(|this, _: &Paste, _, cx| this.paste_image(cx)))
            .on_action(cx.listener(|this, _: &keys::Close, _, cx| {
                if !this.close_help(cx) {
                    this.close(cx);
                }
            }))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                this.attach(paths.paths().to_vec(), cx);
            }))
            .drag_over::<ExternalPaths>(move |pane, _, _, _| pane.bg(look.hover))
            .w_full()
            .map(|pane| match small {
                true => pane.child(self.card(cx)),
                false => pane.h_full().child(self.full(cx)),
            })
    }
}
