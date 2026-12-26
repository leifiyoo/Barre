//! Moves an element with everything on it as one piece, see `Moved` in `barre_glass`.

use barre_glass::{Bend, End, Moved};
use gpui::{
    Bounds, Corners, Edges, Hsla, IntoElement, PaintQuad, Pixels, Point, Styled, Window, canvas,
};

/// The point of an element that keeps its place.
#[derive(Clone, Copy)]
pub enum Still {
    Middle,
    /// The one closest to this point of the window.
    Near(Point<Pixels>),
}

impl Still {
    fn within(self, bounds: Bounds<Pixels>) -> [f32; 2] {
        let point = match self {
            Self::Middle => bounds.center(),
            Self::Near(point) => point.clamp(&bounds.origin, &bounds.bottom_right()),
        };
        [point.x.as_f32(), point.y.as_f32()]
    }
}

/// What goes before and after the content of an element that moves. Nothing while it is at rest,
/// so that text is as sharp as ever.
pub fn ends(bend: Bend, still: Still) -> [Option<impl IntoElement>; 2] {
    // Only our renderer on Windows reads the marks. Elsewhere they would be painted as they
    // are, as red boxes over what moves.
    let moves = cfg!(windows) && bend != Bend::NONE;
    [End::First, End::Last].map(|end| moves.then(|| mark(end, bend, still)))
}

fn mark(end: End, bend: Bend, still: Still) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| paint(end, bend, still, bounds, window),
    )
    .absolute()
    .inset_0()
}

fn paint(end: End, bend: Bend, still: Still, bounds: Bounds<Pixels>, window: &mut Window) {
    let moved = Moved::around(still.within(bounds), bend, window.scale_factor());
    let [fill, border] = moved.mark(end).map(|[h, s, l]| Hsla { h, s, l, a: 1.0 });
    window.paint_quad(PaintQuad {
        bounds,
        corner_radii: Corners::default(),
        background: fill.into(),
        border_widths: Edges::default(),
        border_color: border,
        border_style: gpui::BorderStyle::Solid,
    });
}
