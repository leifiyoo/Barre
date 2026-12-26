//! The pretend mail that the keys of the tour act on.

use gpui::{
    AnyElement, Context, IntoElement, ObjectFit, ParentElement, Styled, StyledImage, Window, div,
    img, px,
};
use gpui_component::{Icon, h_flex, v_flex};

use super::scene::ease;
use super::tour::{Step, Tour};
use crate::theme::{ActiveLook, IconName};
use crate::ui::glow::{Light, color, shine};

const MAILS: [(&str, &str); 3] = [
    ("Mia", "Lunch on Friday?"),
    ("Jonas", "The photos from Sunday"),
    ("Library", "Your book is ready"),
];

impl Tour {
    pub(super) fn stage(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let still = cx.reduce_motion();
        // How far the answer to the key has come.
        let answered = match (self.tried, still) {
            (false, _) => 0.0,
            (true, true) => 1.0,
            (true, false) => ease(self.since.elapsed().as_secs_f32(), 0.0, 0.45),
        };
        let seconds = match still {
            true => 9.0,
            false => self.since.elapsed().as_secs_f32(),
        };
        let moving = !still && ((self.tried && answered < 1.0) || self.step == Step::Ready);
        if moving && !cfg!(test) {
            window.request_animation_frame();
        }
        match self.step {
            Step::Archive => self.mails(answered, cx),
            Step::Write => self.sheet(answered, "To", "New mail", IconName::Write, cx),
            Step::Find => self.sheet(answered, "Search", "Ctrl K", IconName::Search, cx),
            Step::Speak => self.listening(answered, window, cx),
            Step::Ready => Self::rings(seconds, still, cx),
        }
    }

    /// Three mails. The first one leaves to the side.
    fn mails(&self, gone: f32, cx: &mut Context<Self>) -> AnyElement {
        let look = *cx.look();
        let rows = MAILS.iter().enumerate().map(|(at, (from, subject))| {
            let first = at == 0;
            h_flex()
                .relative()
                .left(px(if first { 420.0 * gone } else { 0.0 }))
                .opacity(if first { 1.0 - gone } else { 1.0 })
                // The others move up when it has gone.
                .h(px(if first { 48.0 * (1.0 - gone) } else { 48.0 }))
                .overflow_hidden()
                .px_4()
                .gap_3()
                .bg(if first { look.fill() } else { look.canvas })
                .child(
                    div()
                        .w(px(64.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(*from),
                )
                .child(div().text_color(look.ink_secondary).child(*subject))
        });
        v_flex()
            .size_full()
            .justify_center()
            .children(rows)
            .into_any_element()
    }

    /// A field that comes up when its key is pressed.
    fn sheet(
        &self,
        here: f32,
        label: &'static str,
        name: &'static str,
        icon: IconName,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let look = *cx.look();
        let key = v_flex()
            .items_center()
            .gap_2()
            .text_color(look.ink_secondary)
            .opacity(1.0 - here)
            .child(Icon::new(icon).size(px(28.0)))
            .child(name);
        let field = v_flex()
            .absolute()
            .left(px(24.0))
            .right(px(24.0))
            .top(px(32.0 + 16.0 * (1.0 - here)))
            .gap_3()
            .p_4()
            .rounded(px(12.0))
            .bg(look.pane())
            .shadow_md()
            .opacity(here)
            .child(div().text_color(look.ink_secondary).child(label))
            .child(div().h(px(8.0)).w_2_3().rounded_full().bg(look.fill()))
            .child(div().h(px(8.0)).w_1_2().rounded_full().bg(look.fill()));
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(key)
            .child(field)
            .into_any_element()
    }

    /// The light of the voice panel. No microphone is opened here.
    fn listening(&mut self, here: f32, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let look = *cx.look();
        let glow = (here > 0.0).then(|| {
            let lights: Vec<Light> = [(0x7C5CFF, 0.2), (0x2E90FA, 0.5), (0x00C2D1, 0.8)]
                .into_iter()
                .map(|(hex, middle)| Light {
                    middle: (middle, 1.05),
                    reach: (0.22, 0.25 + 0.5 * here),
                    color: color(hex),
                    strength: 0.85,
                })
                .collect();
            let picture = self
                .glow
                .draw((96, 40), |x, y| shine(&lights, x, y), window);
            img(picture)
                .absolute()
                .size_full()
                .object_fit(ObjectFit::Fill)
                .opacity(here)
        });
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .children(glow)
            .child(Icon::new(IconName::Mic).size(px(40.0)).text_color(look.ink))
            .into_any_element()
    }

    /// A check mark, with rings that run out from it.
    fn rings(seconds: f32, still: bool, cx: &mut Context<Self>) -> AnyElement {
        let look = *cx.look();
        let rings = (0..3).filter(|_| !still).map(|at| {
            let out = ease(seconds, at as f32 * 0.25, 1.4);
            let side = 64.0 + 380.0 * out;
            div()
                .absolute()
                .size(px(side))
                .flex_none()
                .rounded_full()
                .border_2()
                .border_color(look.accent.opacity(0.7 * (1.0 - out)))
        });
        let mark = div()
            .size(px(64.0))
            .rounded_full()
            .bg(look.accent)
            .flex()
            .items_center()
            .justify_center()
            .child(
                Icon::new(IconName::Check)
                    .size(px(32.0))
                    .text_color(gpui::white()),
            );
        div()
            .size_full()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .children(rings)
            .child(mark)
            .into_any_element()
    }
}
