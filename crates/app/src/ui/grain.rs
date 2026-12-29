//! How a small picture of colors is stretched, and the grain that lies over it.

use std::sync::Arc;

use gpui::{Bounds, IntoElement, Pixels, RenderImage, Styled, canvas, point, size};
use image::{Frame, RgbaImage};

/// The colors reach one pixel over the place on each side. Without that, stretching would mix
/// what lies beside them in memory into their edges, and they would fade out there.
pub fn surface(
    colors: Arc<RenderImage>,
    (across, down): (u32, u32),
    round: Pixels,
) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |card, (), window, _| {
            let over = size(
                card.size.width / across as f32,
                card.size.height / down as f32,
            );
            let picture = Bounds::new(
                point(card.left() - over.width, card.top() - over.height),
                size(
                    card.size.width + over.width * 2.0,
                    card.size.height + over.height * 2.0,
                ),
            );
            // Fails only when the graphics card is gone, and then nothing is drawn at all.
            let _ = window.paint_image(card, picture, round.into(), colors, 0, false);
        },
    )
    .absolute()
    .size_full()
}

/// Grain, a pixel of the screen each. It makes the colors look printed, and hides the
/// steps between them.
pub fn grain(width: u32, height: u32) -> Arc<RenderImage> {
    let mut state = 0x9E37_79B9_u32;
    let picture = RgbaImage::from_fn(width.clamp(1, 4_096), height.clamp(1, 4_096), |_, _| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        // Four throws together come close to how film grain spreads.
        let sum: f32 = state.to_le_bytes().into_iter().map(f32::from).sum();
        let value = (sum - 510.0) / 148.0;
        let shade = if value > 0.0 { 255 } else { 0 };
        image::Rgba([shade, shade, shade, (value.abs() * 22.0).min(90.0) as u8])
    });
    Arc::new(RenderImage::new(vec![Frame::new(picture)]))
}
