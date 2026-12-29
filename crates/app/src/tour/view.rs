//! The colors of the opening, one large question and its two answers.

use barre_i18n::t;
use std::time::Duration;

use gpui::prelude::FluentBuilder;
use gpui::{
    Animation, AnimationExt, AnyElement, Context, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Pixels, Render, Role, StatefulInteractiveElement, Styled, Window, div,
    linear_color_stop, linear_gradient, px, rgb, white,
};
use gpui_base::animation::cubic_bezier;
use gpui_component::button::{Button, ButtonCustomVariant, ButtonVariants};
use gpui_component::{h_flex, v_flex};

use super::words::{Words, words};
use super::{LIFT, Question, Tour, stage};
use crate::theme::{ActiveLook, IconName, fonts};
use crate::ui::icon_button;
use crate::welcome::{NIGHT, PAPER, surface};

/// Each question has its own place in the flow of the colors, this far from the last.
const APART: f32 = 9.0;
/// Below this the picture beside the question has no room.
const NARROW: Pixels = px(780.0);

impl Render for Tour {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
        let still = cx.reduce_motion();
        let screen = window.viewport_size();
        let (question, at) = (self.question(), self.at);
        // The colors glide to the place of this question while they flow on.
        let place = crate::motion::follow("tour-place", at as f32, window, cx);
        let time = place * APART
            + match still {
                true => 0.0,
                false => self.started.elapsed().as_secs_f32(),
            };
        if !still && !cfg!(test) {
            window.request_animation_frame();
        }
        let shape = screen.width.as_f32() / screen.height.as_f32().max(1.0);
        let colors = self.backdrop.draw(time, shape, 0.0, window);
        let accounts = self.model.read(cx).accounts.len();
        let words = words(question, accounts);
        let wide = screen.width >= NARROW;
        let size = (screen.width.as_f32() / 28.0).clamp(30.0, 52.0);
        let title = div()
            .font_family(fonts::LOUD)
            .text_size(look.size(size))
            .line_height(gpui::relative(1.2))
            .child(words.title);
        let note = div()
            .text_size(look.size(18.0))
            .text_color(rgb(PAPER))
            .opacity(0.8)
            .child(words.note);
        let answers = match &self.form {
            Some((form, _)) => div()
                .w_full()
                .max_w(look.size(360.0))
                .p_3()
                .rounded(px(34.0))
                .bg(look.canvas)
                .text_color(look.ink)
                .text_size(look.text())
                .font_family(fonts::FAMILY)
                .child(form.clone())
                .into_any_element(),
            None => self.answers(question, &words, cx),
        };
        let asked = v_flex()
            .gap_5()
            .items_start()
            .child(title)
            .children((!words.note.is_empty()).then_some(note))
            .child(answers);
        let rise = Animation::new(Duration::from_millis(520))
            .with_easing(cubic_bezier(0.22, 1.0, 0.36, 1.0));
        let asked = div().flex_1().min_w_0().child(asked).with_animation(
            ("tour-question", at),
            rise,
            |element, part| {
                element
                    .relative()
                    .top(px(36.0 * (1.0 - part)))
                    .opacity(part)
            },
        );
        let picture = (wide && question != Question::Done).then(|| {
            let yes = self.hovered.unwrap_or(true);
            let addresses: Vec<String> = self
                .model
                .read(cx)
                .accounts
                .iter()
                .map(|account| account.address.clone())
                .collect();
            stage::picture(question, yes, &addresses, cx).with_animation(
                ("tour-picture", at),
                Animation::new(LIFT),
                |element, part| element.opacity(part),
            )
        });
        let top = h_flex()
            .h(px(56.0))
            .flex_none()
            .gap_3()
            .child(
                div()
                    .font_family(fonts::OPENING)
                    .text_size(look.size(20.0))
                    .child("Barre"),
            )
            .child(div().flex_1())
            .children((self.questions.len() > 1).then(|| self.progress()))
            .children((at > 0 || self.form.is_some()).then(|| {
                icon_button("tour-back", IconName::Back, t("Back"))
                    .custom(
                        ButtonCustomVariant::new(cx)
                            .color(white().opacity(0.0))
                            .hover(white().opacity(0.18))
                            .active(white().opacity(0.26))
                            .foreground(rgb(PAPER).into()),
                    )
                    .on_click(cx.listener(|this, _, window, cx| this.back(window, cx)))
            }));
        // Lifts like a sheet and leaves the mail that waits below.
        let gone = self.leaving.map_or(0.0, |left| {
            let part = (left.elapsed().as_secs_f32() / LIFT.as_secs_f32()).min(1.0);
            part * part * part
        });
        let page = div()
            .absolute()
            .left_0()
            .right_0()
            .top(-screen.height * gone)
            .h(screen.height)
            .bg(rgb(NIGHT))
            .child(surface(colors, px(0.0)))
            // Darker towards the words, so that they stay readable on every color.
            .child(div().absolute().size_full().bg(linear_gradient(
                180.0,
                linear_color_stop(rgb(NIGHT).opacity(0.0), 0.25),
                linear_color_stop(rgb(NIGHT).opacity(0.5), 1.0),
            )))
            .child(
                v_flex()
                    .absolute()
                    .size_full()
                    .px(px(if wide { 56.0 } else { 28.0 }))
                    .pt(crate::layout::lights(window) + px(8.0))
                    .pb(px(56.0))
                    .text_color(rgb(PAPER))
                    .child(top)
                    .child(
                        h_flex()
                            .flex_1()
                            .min_h_0()
                            .gap_8()
                            .items_end()
                            .child(asked)
                            .children(picture),
                    ),
            );
        div()
            .id("tour")
            .debug_selector(|| "tour".into())
            .role(Role::Dialog)
            .aria_label(words.title)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "enter"
                    && this.focus.is_focused(window)
                    && this.question() == Question::Done
                {
                    this.answer(true, window, cx);
                }
            }))
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .overflow_hidden()
            // Nothing below may be clicked or scrolled while the questions are up.
            .when(self.leaving.is_none(), |root| root.occlude())
            .child(page)
    }
}

impl Tour {
    /// One dot per question, the one on screen drawn out.
    fn progress(&self) -> impl IntoElement + use<> {
        let dots = (0..self.questions.len()).map(|number| {
            let here = number == self.at;
            div()
                .h(px(6.0))
                .w(px(if here { 22.0 } else { 6.0 }))
                .rounded_full()
                .bg(white().opacity(if number <= self.at { 0.9 } else { 0.35 }))
        });
        // A dark ground, because the colors are bright up there at times.
        h_flex()
            .gap(px(6.0))
            .p(px(8.0))
            .rounded_full()
            .bg(rgb(NIGHT).opacity(0.3))
            .children(dots)
    }

    /// The two answers look the same, so that neither is pushed.
    fn answers(&self, question: Question, words: &Words, cx: &mut Context<Self>) -> AnyElement {
        let done = question == Question::Done;
        let answer = |name: &'static str, label: &'static str, yes: bool| {
            let (color, hover, ink) = match done {
                true => (rgb(PAPER).into(), white(), rgb(NIGHT).into()),
                false => (
                    white().opacity(0.18),
                    white().opacity(0.34),
                    rgb(PAPER).into(),
                ),
            };
            // The button mixes its own color down, so the color lies below it.
            let clear = white().opacity(0.0);
            let bare = ButtonCustomVariant::new(cx)
                .color(clear)
                .hover(clear)
                .active(clear)
                .foreground(ink);
            let button = Button::new(name)
                .custom(bare)
                .accessibility_label(label)
                .child(div().text_size(px(18.0)).child(label))
                .h(px(56.0))
                .px(px(30.0))
                .min_w(px(132.0))
                .rounded(px(999.0))
                .on_click(cx.listener(move |this, _, window, cx| this.answer(yes, window, cx)));
            div()
                .id((name, 1_usize))
                .debug_selector(move || name.into())
                .rounded_full()
                .bg(color)
                .hover(move |style| style.bg(hover))
                .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                    // The pointer may reach the other answer before it has left this one.
                    if *over {
                        this.hovered = Some(yes);
                    } else if this.hovered == Some(yes) {
                        this.hovered = None;
                    }
                    cx.notify();
                }))
                .child(button)
        };
        h_flex()
            .flex_wrap()
            .gap_3()
            .child(answer("tour-yes", words.yes, true))
            .children((!done).then(|| answer("tour-no", words.no, false)))
            .into_any_element()
    }
}
