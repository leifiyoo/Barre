//! The light of the website, the start of a sentence, and two large ends to pick from.

use barre_i18n::t;
use std::time::Duration;

use barre_core::protocol::RemoteImages;
use gpui::prelude::FluentBuilder;
use gpui::{
    Animation, AnimationExt, AnyElement, Context, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Render, Role, StatefulInteractiveElement, Styled, TextRun, Window, black, div,
    font, px, relative, rgb, white,
};
use gpui_base::animation::cubic_bezier;
use gpui_component::button::{Button, ButtonCustomVariant, ButtonVariants};
use gpui_component::{Icon, h_flex, v_flex};

use super::silk::NIGHT;
use super::words::{Words, words};
use super::{LIFT, Question, Tour};
use crate::theme::{ActiveLook, IconName, fonts};
use crate::ui::icon_button;

/// How large the two ends are at most.
const LARGEST: f32 = 150.0;
/// The room at each side of them.
const EDGE: f32 = 48.0;

impl Render for Tour {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let still = cx.reduce_motion();
        let screen = window.viewport_size();
        let (question, at) = (self.question(), self.at);
        let time = match still {
            true => 0.0,
            false => self.started.elapsed().as_secs_f32(),
        };
        if !still && !cfg!(test) {
            window.request_animation_frame();
        }
        let light = self.silk.draw(time, screen, window);
        let words = words(question);
        let size = fit(
            &words,
            screen.width.as_f32(),
            screen.height.as_f32(),
            window,
        );
        let asked = v_flex()
            .w_full()
            .items_center()
            .text_center()
            .px(px(EDGE))
            .child(
                div()
                    .text_size(px(24.0))
                    .text_color(white().opacity(0.72))
                    .pb(px(28.0))
                    .child(words.lead),
            )
            // Above the light, where small words can be read.
            .children((!words.note.is_empty()).then(|| {
                div()
                    .mt(px(-16.0))
                    .pb(px(28.0))
                    .text_size(px(16.0))
                    .text_color(white().opacity(0.6))
                    .child(words.note)
            }))
            .children(self.addresses(question, cx))
            .child(match &self.form {
                Some((form, _)) => self.fields(form.clone(), cx),
                None => self.ends(question, &words, size, cx),
            });
        let rise = Animation::new(Duration::from_millis(600))
            .with_easing(cubic_bezier(0.22, 1.0, 0.36, 1.0));
        let asked = div().w_full().child(asked).with_animation(
            ("tour-question", at),
            rise,
            |element, part| {
                element
                    .relative()
                    .top(px(48.0 * (1.0 - part)))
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
            .children((self.questions.len() > 1).then(|| self.progress()))
            .children((at > 0 || self.form.is_some()).then(|| {
                icon_button("tour-back", IconName::Back, t("Back"))
                    .custom(
                        ButtonCustomVariant::new(cx)
                            .color(white().opacity(0.0))
                            .hover(white().opacity(0.18))
                            .active(white().opacity(0.26))
                            .foreground(white()),
                    )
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
            .child(v_flex().flex_1().justify_center().pb(px(64.0)).child(asked));
        div()
            .id("tour")
            .debug_selector(|| "tour".into())
            .role(Role::Dialog)
            .aria_label(words.lead)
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

/// As large as the longer end allows, which differs from language to language.
fn fit(words: &Words, wide: f32, high: f32, window: &Window) -> f32 {
    const SIZE: f32 = 100.0;
    let width = |text: &'static str| {
        let run = TextRun {
            len: text.len(),
            font: font(fonts::OPENING),
            color: black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let shaped = window
            .text_system()
            .shape_line(text.into(), px(SIZE), &[run], None);
        shaped.width.as_f32() / SIZE
    };
    let widest = width(words.yes).max(width(words.no)).max(1.0);
    let room = (wide - EDGE * 2.0) / widest;
    room.min(high * 0.17).clamp(28.0, LARGEST)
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
                .bg(white().opacity(if number <= self.at { 1.0 } else { 0.3 }))
        });
        h_flex().gap(px(7.0)).children(dots)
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
        Some(
            div()
                .mt(px(-16.0))
                .pb(px(28.0))
                .text_size(px(17.0))
                .child(last.join("   ·   "))
                .into_any_element(),
        )
    }

    /// Which end holds already, if the user ever chose.
    fn holds(&self, question: Question, cx: &Context<Self>) -> Option<bool> {
        let settings = &self.model.read(cx).settings;
        match question {
            Question::Accounts | Question::MailApp => Some(false),
            Question::Lock => Some(settings.app_lock),
            Question::Autostart => Some(settings.start_with_windows),
            Question::Images => Some(settings.remote_images == RemoteImages::Always),
            // Neither is pushed until there is an answer.
            Question::Statistics => settings.share_statistics,
            Question::Done => Some(true),
        }
    }

    /// The two ends, one above the other. The one under the pointer is bright, else the
    /// one that holds.
    fn ends(
        &self,
        question: Question,
        words: &Words,
        size: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let bright = self.hovered.or_else(|| self.holds(question, cx));
        let end = |name: &'static str, label: &'static str, yes: bool| {
            let ink = white().opacity(match bright {
                Some(bright) if bright == yes => 1.0,
                Some(_) => 0.25,
                None => 0.6,
            });
            let clear = white().opacity(0.0);
            let bare = ButtonCustomVariant::new(cx)
                .color(clear)
                .hover(clear)
                .active(clear)
                .foreground(ink);
            let button = Button::new(name)
                .custom(bare)
                .accessibility_label(label)
                .child(
                    div()
                        .text_size(px(size))
                        .line_height(relative(1.12))
                        .whitespace_nowrap()
                        .child(label),
                )
                .h(px(size * 1.14))
                .px(px(12.0))
                .on_click(cx.listener(move |this, _, window, cx| this.answer(yes, window, cx)));
            div()
                .id((name, 1_usize))
                .debug_selector(move || name.into())
                .on_hover(cx.listener(move |this, over: &bool, _, cx| {
                    // The pointer may reach the other end before it has left this one.
                    if *over {
                        this.hovered = Some(yes);
                    } else if this.hovered == Some(yes) {
                        this.hovered = None;
                    }
                    cx.notify();
                }))
                .child(button)
        };
        v_flex()
            .items_center()
            .gap(px(8.0))
            .child(end("tour-yes", words.yes, true))
            .children((question != Question::Done).then(|| end("tour-no", words.no, false)))
            .into_any_element()
    }

    fn fields(
        &self,
        form: gpui::Entity<crate::lock::PassphraseForm>,
        cx: &Context<Self>,
    ) -> AnyElement {
        let look = *cx.look();
        div()
            .w_full()
            .max_w(look.size(360.0))
            .p_3()
            .rounded(px(34.0))
            .bg(look.canvas)
            .text_color(look.ink)
            .text_size(look.text())
            .text_left()
            .font_family(fonts::FAMILY)
            .child(form)
            .into_any_element()
    }
}
