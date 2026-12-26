//! Puts the pieces of the envelope together, behind the letter and in front of it.

use gpui::{
    Div, ImageSource, Img, ObjectFit, ParentElement, Pixels, Point, Styled, StyledImage, Window,
    div, img, point, px,
};

use super::envelope::{FLAP, HIGH, Pose, WIDE, flap};
use super::paper::{Paper, Piece, SPREAD};

pub struct Scene<'a> {
    paper: &'a Paper,
    pose: Pose,
    corner: Point<Pixels>,
}

pub fn filled(source: impl Into<ImageSource>) -> Img {
    img(source).absolute().object_fit(ObjectFit::Fill)
}

pub fn layer() -> Div {
    div().absolute().size_full()
}

impl<'a> Scene<'a> {
    pub fn new(paper: &'a Paper, pose: Pose, window: &Window) -> Self {
        // All pieces start on the same pixel, or they would tremble against each other.
        let pixels = window.scale_factor();
        let whole = |at: Pixels| px((at.as_f32() * pixels).round() / pixels);
        let corner = point(whole(pose.body.left()), whole(pose.body.top()));
        Self {
            paper,
            pose,
            corner,
        }
    }

    /// A piece that begins `down` below the upper edge.
    fn piece(&self, piece: &Piece, down: f32, high: f32, opacity: f32) -> Img {
        filled(piece.clone())
            .left(self.corner.x)
            .top(self.corner.y + px(down * self.pose.scale))
            .w(px(WIDE * self.pose.scale))
            .h(px(high * self.pose.scale))
            .opacity(opacity)
    }

    pub fn behind(&self) -> Div {
        let (paper, scale) = (self.paper, self.pose.scale);
        let around = px(SPREAD * scale);
        let shadow = filled(paper.shadow.clone())
            .left(self.corner.x - around)
            .top(self.corner.y - around)
            .w(px(WIDE * scale) + around * 2.0)
            .h(px(HIGH * scale) + around * 2.0);
        let up = -flap(self.pose.turn);
        let open = (up > 0.0).then(|| {
            // It looks down first, away from the light.
            let shade = 0.55 * self.pose.turn.sin();
            [(&paper.lining, 1.0), (&paper.lining_shade, shade)]
                .map(|(piece, opacity)| self.piece(piece, -up, up, opacity))
        });
        layer()
            .child(shadow)
            .child(self.piece(&paper.back, 0.0, HIGH, 1.0))
            .children(open.into_iter().flatten())
    }

    pub fn before(&self) -> Div {
        let paper = self.paper;
        let (down, lift) = (flap(self.pose.turn), self.pose.turn.sin());
        let closed = (down > 0.0).then(|| {
            let part = down / FLAP;
            [
                (&paper.cast, 16.0 * lift, HIGH * part, 0.5 * part.min(1.0)),
                (&paper.flap, 0.0, down, 1.0),
                (&paper.flap_shine, 0.0, down, 0.3 * lift),
            ]
            .map(|(piece, top, high, opacity)| self.piece(piece, top, high, opacity))
        });
        layer()
            .child(self.piece(&paper.pocket, 0.0, HIGH, 1.0))
            .child(self.piece(&paper.light, 0.0, HIGH, self.pose.light))
            .children(closed.into_iter().flatten())
    }
}
