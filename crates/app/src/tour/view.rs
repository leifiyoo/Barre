//! The light of the website and a few plain lines, each with a field that a click
//! changes.

use std::time::Duration;

use barre_i18n::t;
use gpui::prelude::FluentBuilder;
use gpui::{
    Animation, AnimationExt, AnyElement, Context, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Render, Role, StatefulInteractiveElement, Styled, Window, div, px, rgb, white,
};
use gpui_base::animation::cubic_bezier;
use gpui_component::button::{Button, ButtonCustomVariant, ButtonVariants};
use gpui_component::{Icon, h_flex, v_flex};

use super::silk::NIGHT;
use super::words::words;
use super::{LIFT, Question, Tour};
use crate::theme::{ActiveLook, IconName, fonts};

/// How large the lines are at most.
const LARGEST: f32 = 34.0;

impl Render for Tour {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let still = cx.reduce_motion();
        let screen = window.viewport_size();
        let time = match still {
            true => 0.0,
            false => self.started.elapsed().as_secs_f32(),
        };
        if !still && !cfg!(test) {
            window.request_animation_frame();
        }
        let light = self.silk.draw(time, screen, window);
        let size = (screen.height.as_f32() / 22.0)
            .min(screen.width.as_f32() / 32.0)
            .clamp(18.0, LARGEST);
        let lines = match &self.form {
            Some((form, _)) => self.fields(form.clone(), cx),
            None => self.lines(size, cx),
        };
        let rise = Animation::new(Duration::from_millis(600))
            .with_easing(cubic_bezier(0.22, 1.0, 0.36, 1.0));
        let lines = div().w_full().child(lines).with_animation(
            ("tour-lines", usize::from(self.form.is_some())),
            rise,
            |element, part| {
                element
                    .relative()
                    .top(px(32.0 * (1.0 - part)))
                    .opacity(part)
            },
        );
        let top = h_flex()
            .h(px(56.0))
            .w_full()
            .flex_none()
            .gap_3()
            .px(px(32.0))
            .child(Icon::new(IconName::Mark).size(px(20.0)).text_color(white()))
            .child(div().text_size(px(21.0)).child("Barre"))
            .child(div().flex_1())
            .children(self.form.is_some().then(|| {
                plain("tour-back", t("Back"), 16.0, cx)
                    .on_click(cx.listener(|this, _, window, cx| this.back(window, cx)))
            }));
        // Lifts like a sheet and leaves the mail that waits below.
        let gone = self.leaving.map_or(0.0, |left| {
            let part = (left.elapsed().as_secs_f32() / LIFT.as_secs_f32()).min(1.0);
            part * part * part
        });
        let page = v_flex()
            .absolute()
            .left_0()
            .right_0()
            .top(-screen.height * gone)
            .h(screen.height)
            .bg(rgb(NIGHT))
            .text_color(white())
            .font_family(fonts::OPENING)
            .pt(crate::layout::lights(window) + px(8.0))
            .child(light)
            .child(top)
            .child(
                // Scrolls in a window too small for all of it.
                div()
                    .id("tour-page")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(v_flex().min_h_full().justify_center().py_4().child(lines)),
            );
        div()
            .id("tour")
            .debug_selector(|| "tour".into())
            .role(Role::Dialog)
            .aria_label(t("Set up Barre"))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "enter" && this.focus.is_focused(window) {
                    this.done(cx);
                }
            }))
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .overflow_hidden()
            // Nothing below may be clicked or scrolled while the page is up.
            .when(self.leaving.is_none(), |root| root.occlude())
            .child(page)
    }
}

/// A button on the night, without the looks of the app.
fn plain(name: &'static str, label: &'static str, size: f32, cx: &Context<Tour>) -> Button {
    let clear = white().opacity(0.0);
    let bare = ButtonCustomVariant::new(cx)
        .color(clear)
        .hover(white().opacity(0.14))
        .active(white().opacity(0.22))
        .foreground(white());
    Button::new(name)
        .custom(bare)
        .accessibility_label(label)
        .child(div().text_size(px(size)).whitespace_nowrap().child(label))
        .h(px(size * 1.7))
        .px(px(size * 0.6))
        .rounded(px(size))
}

fn name(question: Question) -> &'static str {
    match question {
        Question::Accounts => "tour-accounts",
        Question::Autostart => "tour-autostart",
        Question::Images => "tour-images",
        Question::Lock => "tour-lock",
        Question::MailApp => "tour-mail-app",
        Question::Statistics => "tour-statistics",
    }
}

impl Tour {
    fn lines(&self, size: f32, cx: &mut Context<Self>) -> AnyElement {
        let settings = self.model.read(cx).settings.clone();
        let lines: Vec<AnyElement> = self
            .questions
            .iter()
            .map(|&question| {
                let words = words(question, &settings);
                let id = name(question);
                let field = div()
                    .debug_selector(move || id.into())
                    .rounded(px(size))
                    .border_1()
                    .border_color(white().opacity(0.3))
                    .bg(rgb(NIGHT))
                    .child(plain(id, words.value, size, cx).on_click(
                        cx.listener(move |this, _, window, cx| this.change(question, window, cx)),
                    ));
                v_flex()
                    .items_center()
                    .gap_1()
                    .child(
                        h_flex()
                            .flex_wrap()
                            .justify_center()
                            .gap(px(size * 0.5))
                            .child(
                                div()
                                    .text_size(px(size))
                                    .text_color(white().opacity(0.78))
                                    .child(words.label),
                            )
                            .child(field),
                    )
                    .children(self.addresses(question, cx))
                    .children((!words.note.is_empty()).then(|| small(words.note)))
                    .into_any_element()
            })
            .collect();
        // Only one line is left for whoever just has to answer it.
        let hint = small(t("Click a field to change it."));
        let done = div()
            .debug_selector(|| "tour-done".into())
            .rounded_full()
            .bg(white())
            .child(
                plain("tour-done", t("Done"), 17.0, cx)
                    .custom(
                        ButtonCustomVariant::new(cx)
                            .color(white().opacity(0.0))
                            .hover(rgb(NIGHT).into())
                            .foreground(rgb(NIGHT).into()),
                    )
                    .px(px(32.0))
                    .on_click(cx.listener(|this, _, _, cx| this.done(cx))),
            );
        v_flex()
            .w_full()
            .items_center()
            .text_center()
            .px(px(24.0))
            .gap(px(size * 0.5))
            .children(lines)
            .child(hint)
            .child(done)
            .into_any_element()
    }

    /// The mailboxes so far, as plain words.
    fn addresses(&self, question: Question, cx: &Context<Self>) -> Option<AnyElement> {
        if question != Question::Accounts {
            return None;
        }
        let accounts = self.model.read(cx).accounts.iter();
        // The last ones, so that the one just added is seen.
        let mut last: Vec<String> = accounts
            .rev()
            .take(3)
            .map(|account| account.address.clone())
            .collect();
        last.reverse();
        Some(small(last.join("   ·   ")))
    }

    fn fields(
        &self,
        form: gpui::Entity<crate::lock::PassphraseForm>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let look = *cx.look();
        let fields = div()
            .w_full()
            .max_w(look.size(360.0))
            .p_3()
            .rounded(px(34.0))
            .bg(look.canvas)
            .text_color(look.ink)
            .text_size(look.text())
            .text_left()
            .font_family(fonts::FAMILY)
            .child(form);
        v_flex().items_center().child(fields).into_any_element()
    }
}

fn small(text: impl Into<gpui::SharedString>) -> AnyElement {
    div()
        .text_size(px(14.0))
        .text_color(white().opacity(0.6))
        .child(text.into())
        .into_any_element()
}
