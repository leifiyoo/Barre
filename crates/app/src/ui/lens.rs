//! A thumb that slides along a control. At rest it is a plain pill. While it is held or
//! on its way it lifts off and is a lens of glass over what is written there.

use std::time::Instant;

use barre_glass::{Lens, MOUSE, Material, Shape, Spring, band};
use gpui::{
    App, Context, DispatchPhase, Div, ElementId, Entity, Hsla, IntoElement, MouseButton,
    MouseMoveEvent, MouseUpEvent, Pixels, Styled, Window, canvas, div, px,
};

use crate::theme::ActiveLook;

/// A frame after a pause has nothing to measure from.
const FIRST: f32 = 1.0 / 60.0;

/// Where the pointer went down and where it is.
#[derive(Clone, Copy)]
struct Drag {
    from: f32,
    now: f32,
    /// Where the thumb was.
    start: f32,
}

pub struct Thumb {
    lens: Lens,
    material: Material,
    pub x: Spring,
    pub width: Spring,
    drag: Option<Drag>,
    /// Whether the last press moved it. Its click means nothing then.
    pub dragged: bool,
    last: Option<Instant>,
}

/// The size of a thumb on its track and off it.
#[derive(Clone, Copy)]
pub struct Sizes {
    pub rest: [f32; 2],
    pub lifted: [f32; 2],
}

impl Thumb {
    pub fn new(material: Material, x: Spring, width: f32) -> Self {
        Self {
            lens: Lens::new(material),
            material,
            x,
            width: Spring::new(width, (0.25, 1.0)),
            drag: None,
            dragged: false,
            last: None,
        }
    }

    /// Lifts it and lets it follow the pointer.
    ///
    /// `start` is the middle of what was pressed, to which it comes.
    pub fn press(&mut self, at: Pixels, start: f32, cx: &mut Context<Self>) {
        let at = at.as_f32();
        self.dragged = false;
        self.drag = Some(Drag {
            from: at,
            now: at,
            start,
        });
        self.lens.lift();
        cx.notify();
    }

    /// Lifts it for its way to another place.
    pub fn hop(&mut self) {
        self.lens.lift();
        self.lens.lower();
    }

    /// Where the pointer wants it, while it is held.
    pub fn wanted(&self) -> Option<f32> {
        self.drag.map(|drag| drag.start + drag.now - drag.from)
    }

    /// Sends it to `wanted`, which it leaves behind beyond `low` and `high`.
    pub fn pull(&mut self, wanted: f32, low: f32, high: f32) {
        let inside = wanted.clamp(low, high);
        let held = match self.material {
            Material::Knob => (0.3, 1.0),
            _ => (0.2, 0.85),
        };
        self.x.to_in(inside + band(wanted - inside, MOUSE), held);
    }

    /// One frame. Asks for another while it moves.
    pub fn step(&mut self, sizes: Sizes, window: &mut Window, cx: &App) {
        if cx.reduce_motion() {
            self.lens.settle();
            self.x.jump(self.x.target());
            self.width.jump(self.width.target());
            return;
        }
        let now = Instant::now();
        let seconds = self
            .last
            .map_or(FIRST, |last| (now - last).as_secs_f32())
            .min(0.05);
        let moving = self.x.step(seconds, 0.01)
            | self.width.step(seconds, 0.01)
            | self
                .lens
                .step(self.x.value, sizes.rest, sizes.lifted, seconds);
        self.last = moving.then_some(now);
        if moving {
            window.request_animation_frame();
        }
    }

    fn shape(&self, middle: f32, sizes: Sizes) -> Shape {
        self.lens
            .shape([self.x.value, middle], sizes.rest, sizes.lifted)
    }

    /// The plain pill. It lies below the words of a choice, and over the glass of a
    /// knob, which has none.
    pub fn pill(&self, middle: f32, sizes: Sizes, color: Hsla, cx: &App) -> Div {
        // Without glass nothing takes its place while it is lifted.
        let shown = match cx.look().glass {
            Some(_) => 1.0 - self.lens.glass(),
            None => 1.0,
        };
        place(self.shape(middle, sizes)).bg(color.opacity(shown))
    }

    /// The glass, which lies over them. `None` at rest.
    pub fn glass(&self, middle: f32, sizes: Sizes, cx: &App) -> Option<Div> {
        let lift = self.lens.glass();
        let color = cx.look().glass(self.material, lift, 0.0)?;
        (lift > 0.0).then(|| place(self.shape(middle, sizes)).bg(color))
    }
}

fn place(shape: Shape) -> Div {
    let Shape {
        center: [x, y],
        size: [wide, high],
    } = shape;
    div()
        .absolute()
        .left(px(x - wide / 2.0))
        .top(px(y - high / 2.0))
        .w(px(wide))
        .h(px(high))
        .rounded(px(wide.min(high) / 2.0))
}

/// Follows the pointer while it is held, also
/// outside of the control. `drop` gets the place where it is let go.
///
/// It listens all the time: a quick click is over before the frame after the press, and
/// the thumb would stay in the air.
pub fn follow_pointer(
    thumb: &Entity<Thumb>,
    drop: impl Fn(f32, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let thumb = thumb.clone();
    canvas(
        |_, _, _| (),
        move |_, (), window, _| {
            let held = thumb.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                if phase != DispatchPhase::Capture || held.read(cx).drag.is_none() {
                    return;
                }
                held.update(cx, |thumb, cx| {
                    if let Some(drag) = &mut thumb.drag {
                        drag.now = event.position.x.as_f32();
                        cx.notify();
                    }
                });
            });
            let held = thumb.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                    return;
                }
                let Some(wanted) = held.read(cx).wanted() else {
                    return;
                };
                held.update(cx, |thumb, cx| {
                    thumb.drag = None;
                    thumb.lens.lower();
                    cx.notify();
                });
                drop(wanted, window, cx);
            });
        },
    )
    .absolute()
    .inset_0()
}

/// To whole pixels of the screen. Otherwise the gap around a thumb is rounded on each
/// side by itself, and the thumb sits off the middle.
pub fn whole(length: f32, window: &Window) -> f32 {
    let scale = window.scale_factor();
    (length * scale).round() / scale
}

/// The thumb of this control, kept from frame to frame.
pub fn thumb(
    id: impl Into<ElementId>,
    window: &mut Window,
    cx: &mut App,
    new: impl FnOnce() -> Thumb,
) -> Entity<Thumb> {
    window.use_keyed_state(id, cx, |_, _| new())
}
