//! The panel at the foot of the window, with a light that rises with the voice.

use barre_core::mime::Address;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, KeyDownEvent, ObjectFit, ParentElement,
    Render, Role, StatefulInteractiveElement, Styled, StyledImage, Window, div, img, px,
};
use gpui_component::{h_flex, v_flex};

use super::pane::{Step, VoicePane};
use crate::motion;
use crate::theme::ActiveLook;
use crate::ui::glow::{Light, color, shine};
use crate::ui::{plain_button, primary_button, quiet_button};

const WIDTH: f32 = 440.0;
const ROUND: f32 = 20.0;
/// The light covers the foot of the panel, up to here.
const GLOW_HIGH: f32 = 120.0;

/// From the deep blue of Barre to teal and violet at the sides.
const LOBES: [u32; 5] = [0x7C5CFF, 0x2E90FA, 0x38BDF8, 0x0074D0, 0x00C2D1];

/// The lights of one moment. `level` is the loudness, `busy` gathers them into one
/// beam that sweeps while Barre thinks.
fn lights(time: f32, level: f32, busy: bool) -> Vec<Light> {
    let count = LOBES.len() as f32;
    let lobes = LOBES.iter().enumerate().map(|(at, hex)| {
        let at = at as f32;
        let (middle, high) = if busy {
            let beam = 0.5 + 0.36 * (time * 2.4).sin();
            (beam + (at - 2.0) * 0.035, 0.42)
        } else {
            // The colors travel while a voice is heard, and take turns in the middle.
            let place = (at / count + time * 0.07).fract();
            let middle = 0.1 + place * 0.8;
            let near = 1.0 - (middle - 0.5).abs() * 2.0;
            let beat = 0.75 + 0.25 * (time * (5.0 + at) + at * 1.7).sin();
            (middle, 0.2 + near * (0.12 + 0.75 * level * beat))
        };
        Light {
            middle: (middle, 1.04),
            reach: (if busy { 0.11 } else { 0.17 }, high),
            color: color(*hex),
            strength: 0.85,
        }
    });
    let line = Light {
        middle: (0.5, 1.0),
        reach: (0.34 + 0.2 * level, 0.07),
        color: color(0xBFE3FF),
        strength: if busy { 0.0 } else { 0.9 },
    };
    lobes.chain([line]).collect()
}

impl Render for VoicePane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = *cx.look();
        let still = cx.reduce_motion();
        let (level, busy) = match &self.step {
            Step::Listening(ear) => (Some(ear.level()), false),
            Step::Writing(_) | Step::Finding(_) => (Some(0.4), true),
            _ => (None, false),
        };
        let glow = level.map(|level| {
            self.shown += (level - self.shown) * if level > self.shown { 0.35 } else { 0.08 };
            let time = match still {
                true => 0.3,
                false => self.since.elapsed().as_secs_f32(),
            };
            let all = lights(time, self.shown, busy);
            let strength = if look.canvas.l < 0.5 { 1.0 } else { 0.75 };
            if !cfg!(test) {
                window.request_animation_frame();
            }
            self.glow.draw(
                (96, 36),
                |x, y| {
                    let (mixed, cover) = shine(&all, x, y);
                    (mixed, cover * strength)
                },
                window,
            )
        });
        let body = self.body(cx);
        let panel = v_flex()
            .id("voice-panel")
            .debug_selector(|| "voice-panel".into())
            .occlude()
            .relative()
            .w(look.size(WIDTH))
            .max_w_full()
            .rounded(px(ROUND))
            .border_1()
            .border_color(look.ring())
            .bg(look.pane())
            .shadow(look.lift())
            .children(glow.map(|picture| {
                img(picture)
                    .absolute()
                    .left_0()
                    .bottom_0()
                    .w_full()
                    .h(look.size(GLOW_HIGH))
                    .rounded(px(ROUND - 1.0))
                    .object_fit(ObjectFit::Fill)
            }))
            .child(body);
        div()
            .id("voice")
            .role(Role::Dialog)
            .aria_label("Speak a mail")
            .key_context("Voice")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if event.keystroke.key == "enter" {
                    this.enter(cx);
                }
            }))
            .size_full()
            .flex()
            .items_end()
            .justify_center()
            .p_6()
            .child(motion::open(panel, "voice-in"))
    }
}

impl VoicePane {
    fn body(&self, cx: &mut Context<Self>) -> AnyElement {
        let look = *cx.look();
        let page = v_flex()
            .relative()
            .w_full()
            .items_center()
            .text_center()
            .gap_2()
            .px_6()
            .pt_5()
            .pb_5()
            .text_size(look.text());
        let head = |text: String| {
            div()
                .text_size(look.text_body())
                .child(text)
        };
        let gray = |text: String| div().text_color(look.ink_secondary).child(text);
        let cancel = quiet_button("voice-cancel", "Cancel")
            .debug_selector(|| "voice-cancel".into())
            .on_click(cx.listener(|this, _, _, cx| this.close(cx)));
        match &self.step {
            Step::Missing(error) => {
                let get = primary_button("voice-download", "Download")
                    .debug_selector(|| "voice-download".into())
                    .on_click(cx.listener(|this, _, _, cx| this.download(cx)));
                let about = format!(
                    "Downloaded once, {} MB from huggingface.co. Your voice stays on this computer.",
                    self.megabytes()
                );
                page.child(head("Voice needs a speech model".into()))
                    .child(gray(about))
                    .children(
                        error
                            .clone()
                            .map(|error| div().text_color(look.negative).child(error)),
                    )
                    .child(h_flex().gap_2().pt_2().child(get).child(cancel))
            }
            Step::Downloading(percent) => page
                .child(head(format!("Downloading… {percent} %")))
                .child(cancel),
            Step::Opening => page.child(head("Opening the microphone…".into())).child(cancel),
            Step::Listening(_) => {
                let hint = match self.answered() {
                    Some(from) if !from.is_empty() => format!("Say your answer to {from}."),
                    _ => "Say who it is for and what it is about.".to_owned(),
                };
                let done = primary_button("voice-done", "Done")
                    .debug_selector(|| "voice-done".into())
                    .on_click(cx.listener(|this, _, _, cx| this.done(cx)));
                page.pb(look.size(36.0))
                    .child(head("Listening".into()))
                    .child(gray(hint))
                    .children((!self.has_ai(cx)).then(|| {
                        gray("No AI is connected, so your words become the text.".into())
                    }))
                    .child(h_flex().gap_2().pt_2().child(done).child(cancel))
            }
            Step::Writing(words) => page
                .pb(look.size(36.0))
                .child(head("Writing…".into()))
                .children(
                    words
                        .clone()
                        .map(|words| gray(format!("“{words}”")).line_clamp(4)),
                )
                .child(cancel),
            Step::Finding(_) => page.pb(look.size(36.0)).child(head("Writing…".into())),
            Step::Choosing(name, people) => {
                let rows = people.iter().enumerate().map(|(at, person)| {
                    let chosen = person.clone();
                    plain_button(("voice-person", at), shown(person))
                        .w_full()
                        .debug_selector(move || format!("voice-person-{at}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.choose(Some(chosen.clone()), cx);
                        }))
                });
                let none = quiet_button("voice-nobody", "Leave empty")
                    .on_click(cx.listener(|this, _, _, cx| this.choose(None, cx)));
                page.child(head(format!("Who is “{name}”?")))
                    .child(v_flex().w_full().gap_1().children(rows))
                    .child(h_flex().gap_2().child(none).child(cancel))
            }
            Step::Failed(reason) => {
                let again = primary_button("voice-again", "Try again")
                    .debug_selector(|| "voice-again".into())
                    .on_click(cx.listener(|this, _, _, cx| this.listen(cx)));
                page.child(
                    div()
                        .id("voice-error")
                        .role(Role::Alert)
                        .aria_label(reason.clone())
                        .child(reason.clone()),
                )
                .child(h_flex().gap_2().pt_2().child(again).child(cancel))
            }
        }
        .into_any_element()
    }
}

fn shown(person: &Address) -> String {
    match &person.name {
        Some(name) if !name.is_empty() => format!("{name} <{}>", person.email),
        _ => person.email.clone(),
    }
}
