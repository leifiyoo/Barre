//! Moves an element with everything on it as one piece, see `Moved` in `barre_glass`.

use barre_glass::{Bend, End, Moved};
use gpui::{Bounds, Corners, Edges, Hsla, IntoElement, PaintQuad, Pixels, Styled, Window, canvas};

/// What goes before and after the content of an element that moves. `still` is the point
/// that keeps its place, in parts of the width and height. Nothing while it is at rest,
/// so that text is as sharp as ever.
pub fn ends(bend: Bend, still: [f32; 2]) -> [Option<impl IntoElement>; 2] {
    [End::First, End::Last].map(|end| (bend != Bend::NONE).then(|| mark(end, bend, still)))
}

fn mark(end: End, bend: Bend, still: [f32; 2]) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| paint(end, bend, still, bounds, window),
    )
    .absolute()
    .inset_0()
}

fn paint(end: End, bend: Bend, still: [f32; 2], bounds: Bounds<Pixels>, window: &mut Window) {
    let point = [
        bounds.origin.x.as_f32() + still[0] * bounds.size.width.as_f32(),
        bounds.origin.y.as_f32() + still[1] * bounds.size.height.as_f32(),
    ];
    let moved = Moved::around(point, bend, window.scale_factor());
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
