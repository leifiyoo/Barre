//! Makes the open mail larger or smaller, with Ctrl and the wheel. The size stays
//! for the next mail, until Ctrl 0.

use gpui::{
    Context, DispatchPhase, HitboxBehavior, IntoElement, Pixels, ScrollDelta, ScrollEvent, Styled,
    canvas, point, px,
};

use super::ReaderPane;

const STEPS: [f32; 12] = [
    0.5, 0.67, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0,
];
/// A touchpad sends many small moves. This far is one step.
const NOTCH: Pixels = px(50.0);

pub struct Zoom {
    pub factor: f32,
    /// Moves of a touchpad that were not yet a step.
    wheel: Pixels,
}

impl Default for Zoom {
    fn default() -> Self {
        Self {
            factor: 1.0,
            wheel: px(0.0),
        }
    }
}

impl Zoom {
    /// The steps that a turn of the wheel stands for: up, down or none.
    fn turned(&mut self, delta: ScrollDelta) -> i8 {
        let way = match delta {
            ScrollDelta::Lines(lines) => lines.y,
            ScrollDelta::Pixels(moved) => {
                self.wheel += moved.y;
                if self.wheel.abs() < NOTCH {
                    return 0;
                }
                std::mem::take(&mut self.wheel).as_f32()
            }
        };
        match way {
            way if way > 0.0 => 1,
            way if way < 0.0 => -1,
            _ => 0,
        }
    }
}

fn step(factor: f32, way: i8) -> f32 {
    let next = match way {
        1 => STEPS.iter().find(|step| **step > factor),
        -1 => STEPS.iter().rev().find(|step| **step < factor),
        _ => None,
    };
    next.copied().unwrap_or(factor)
}

impl ReaderPane {
    pub fn reset_zoom(&mut self, cx: &mut Context<Self>) {
        self.set_zoom(1.0, cx);
    }

    fn set_zoom(&mut self, factor: f32, cx: &mut Context<Self>) {
        if factor == self.zoom.factor {
            return;
        }
        // About the same words stay in view.
        let offset = self.scroll.offset();
        let grown = factor / self.zoom.factor;
        self.scroll.set_offset(point(offset.x, offset.y * grown));
        self.zoom.factor = factor;
        cx.notify();
    }

    /// Lies over the mail and takes the wheel before the mail scrolls.
    pub(super) fn zoom_wheel(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let this = cx.weak_entity();
        canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |_, hitbox, window, _| {
                window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                    let is_mine = phase == DispatchPhase::Capture
                        && (event.modifiers.control || event.modifiers.secondary(cx))
                        && hitbox.should_handle_scroll(window);
                    if !is_mine {
                        return;
                    }
                    cx.stop_propagation();
                    // Fails only when the window is gone.
                    let _ = this.update(cx, |this, cx| {
                        let way = this.zoom.turned(event.delta);
                        this.set_zoom(step(this.zoom.factor, way), cx);
                    });
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_goes_in_steps_and_stops_at_both_ends() {
        assert_eq!(step(1.0, 1), 1.1);
        assert_eq!(step(1.0, -1), 0.9);
        assert_eq!(step(3.0, 1), 3.0);
        assert_eq!(step(0.5, -1), 0.5);
        assert_eq!(step(1.25, 0), 1.25);
    }

    #[test]
    fn small_moves_of_a_touchpad_add_up() {
        let mut zoom = Zoom::default();
        let moved = ScrollDelta::Pixels(point(px(0.0), px(20.0)));
        assert_eq!(zoom.turned(moved), 0);
        assert_eq!(zoom.turned(moved), 0);
        assert_eq!(zoom.turned(moved), 1);
        assert_eq!(zoom.turned(moved), 0);
    }
}
