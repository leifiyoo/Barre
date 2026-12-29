//! What makes a menu look different from a button: the inputs of the glass filter.
//!
//! The numbers are those of UIKit on iOS 27 as Glass-HQ measured them. Lengths are
//! in points, which are logical pixels here.

use std::f32::consts::{FRAC_PI_2, PI};

use crate::Material;

macro_rules! recipe {
    ($($(#[$doc:meta])* $field:ident,)*) => {
        /// The inputs of the shader, in its order.
        #[derive(Debug, Clone, Copy, PartialEq, Default)]
        pub struct Recipe {
            $($(#[$doc])* pub $field: f32,)*
        }

        /// Their names. The shader has the same ones, which a test compares.
        pub const FIELDS: &[&str] = &[$(stringify!($field),)*];

        impl Recipe {
            pub fn to_array(self) -> [f32; FIELDS.len()] {
                [$(self.$field,)*]
            }

            /// Part of the way to another one.
            pub fn mix(self, to: Self, amount: f32) -> Self {
                Self { $($field: self.$field + (to.$field - self.$field) * amount,)* }
            }
        }
    };
}

recipe! {
    /// How far the ray through the bevel is bent, and how wide the bevel is.
    inner_amount,
    inner_height,
    /// A second ray, mixed in over the last point of the edge.
    outer_amount,
    outer_height,
    outer_opacity,
    /// The blur of what is bent, and its share at four depths from the edge.
    blur,
    blur_depth,
    blur_at0,
    blur_at1,
    blur_at2,
    blur_at3,
    /// An unbent, blurred fill that evens out what is behind.
    fill_blur,
    fill_darken,
    fill_lighten,
    fill_normal,
    max_luma,
    /// Color from beyond the edge, on large glass.
    bleed,
    bleed_blur,
    bleed_opacity,
    bleed_darkens,
    /// How far the bend leans from the edge towards the center.
    ovalization,
    /// The soft inner shadow.
    ring_width,
    ring_blur,
    ring_offset,
    ring_opacity,
    ring_mask,
    shadow_opacity,
    shadow_radius,
    shadow_offset,
    shadow_alpha,
    /// The hairline around the edge, from the left and the right.
    rim_amount,
    rim_height,
    rim_spread,
    rim_offset,
    rim_bias,
    /// The light along the top and the bottom.
    highlight,
    highlight_spread,
    highlight_saturation,
    highlight_gain,
    highlight_lift,
    /// Lenses only: colored fringes, and how what is under them bends.
    fringe,
    fringe_angle,
    fringe_band,
    warp_amount,
    warp_height,
    label_amount,
    label_height,
    content_amount,
    content_height,
    /// How much of the tint is laid over.
    tint_amount,
    /// Light under a finger.
    glow_gain,
    glow,
    glow_fill,
    glow_radius,
    opacity,
    /// Only for the matrices, which are made before the shader runs.
    face_white,
    face_black,
    face_saturation,
    face_veil,
    bleed_white,
    bleed_black,
    bleed_saturation,
}

const NONE: Recipe = Recipe {
    inner_amount: 0.0,
    inner_height: 1.0,
    outer_amount: 0.0,
    outer_height: 1.0,
    outer_opacity: 0.0,
    blur: 0.0,
    blur_depth: -10.0,
    blur_at0: 1.0,
    blur_at1: 1.0,
    blur_at2: 1.0,
    blur_at3: 1.0,
    fill_blur: 0.0,
    fill_darken: 0.0,
    fill_lighten: 0.0,
    fill_normal: 0.0,
    max_luma: 1.0,
    bleed: 0.0,
    bleed_blur: 0.0,
    bleed_opacity: 0.0,
    bleed_darkens: 0.0,
    ovalization: 0.0,
    ring_width: 0.0,
    ring_blur: 1.0,
    ring_offset: 0.0,
    ring_opacity: 0.0,
    ring_mask: 1.0,
    shadow_opacity: 0.0,
    shadow_radius: 1.0,
    shadow_offset: 8.0,
    shadow_alpha: 1.0,
    rim_amount: 0.4,
    rim_height: 0.0,
    rim_spread: 5.0 * PI / 12.0,
    rim_offset: 0.0,
    rim_bias: 0.0,
    highlight: 0.0,
    highlight_spread: 80.0 * PI / 180.0,
    highlight_saturation: 1.1765,
    highlight_gain: 0.9118,
    highlight_lift: 0.1471,
    fringe: 0.0,
    fringe_angle: FRAC_PI_2,
    fringe_band: 1.0,
    warp_amount: 0.0,
    warp_height: 1.0,
    label_amount: 0.0,
    label_height: 0.0,
    content_amount: 0.0,
    content_height: 1.0,
    tint_amount: 0.0,
    glow_gain: 1.67,
    glow: 0.0,
    glow_fill: 0.0,
    glow_radius: 1.0,
    opacity: 1.0,
    face_white: 1.0,
    face_black: 0.0,
    face_saturation: 1.0,
    face_veil: 0.0,
    bleed_white: 1.0,
    bleed_black: 0.0,
    bleed_saturation: 1.0,
};

fn lerp(from: f32, to: f32, amount: f32) -> f32 {
    from + (to - from) * amount
}

/// The hairline is a part of a pixel of the screen, so it depends on its scale.
fn rim(scale: f32) -> (f32, f32) {
    let pixel = 1.0 / scale;
    match pixel < 0.5 {
        true => (1.6 * pixel, -0.3),
        false => (pixel, -0.25),
    }
}

fn highlight_spread(side: f32) -> f32 {
    let large = ((side - 96.0) / 96.0).clamp(0.0, 1.0);
    lerp(80.0 * PI / 180.0, FRAC_PI_2, large)
}

impl Recipe {
    /// `side` is the shorter side of the shape and `scale` that of the screen. A lens
    /// or knob that is not lifted, `lift` 0, cannot be seen.
    pub fn new(material: Material, side: f32, dark: bool, scale: f32, lift: f32) -> Self {
        let lifted = |knob| Self::lifted(side, knob, dark, scale);
        match material {
            Material::Regular => Self::regular(side, dark, scale, lift),
            Material::Clear => Self::clear(side, scale),
            Material::Lens => NONE.mix(lifted(false), lift),
            Material::Knob => {
                let lowered = Self {
                    blur: 6.0,
                    warp_amount: 50.0,
                    warp_height: 36.0,
                    ..NONE
                };
                lowered.mix(lifted(true), lift)
            }
        }
    }

    fn regular(side: f32, dark: bool, scale: f32, lift: f32) -> Self {
        let by = |light: f32, night: f32| if dark { night } else { light };
        // A button turns into a menu between 64 and 160 points. A lifted pane is a
        // menu however short it is: its two lines must still be read.
        let grown = ((side - 64.0) / 96.0).clamp(0.0, 1.0);
        let large = if lift > 0.5 { 1.0 } else { grown };
        let (rim_height, rim_bias) = rim(scale);
        Self {
            inner_amount: -(side / 2.0).min(60.0),
            inner_height: (side / 4.0).min(20.0),
            outer_amount: (side / 4.0).max(16.0),
            outer_height: (side / 5.0).max(16.0),
            outer_opacity: 0.6,
            blur: lerp(5.0, 14.0, large),
            blur_depth: -side / 2.0,
            // The original leaves what a button bends sharp. Words below it then show
            // as jagged copies, so it is blurred too. A menu has the measured shares.
            blur_at0: lerp(0.6, 0.8, large),
            blur_at1: lerp(0.6, 0.4, large),
            blur_at2: lerp(0.6, 0.5, large),
            blur_at3: 1.0,
            fill_blur: 8.0,
            fill_darken: by(0.0, 0.9),
            fill_lighten: by(0.9, 0.0),
            fill_normal: 0.5,
            face_white: by(1.03, 1.125),
            face_black: by(0.4, 0.125),
            // Pictures below a menu must not color its words.
            face_saturation: lerp(by(1.2, 1.3), 0.5, large),
            // More on a menu than in the original: its lines are read, not only seen.
            face_veil: by(lerp(0.2, 0.72, large), 0.0),
            max_luma: by(0.94, (0.6 * (1.0 - large)).max(0.24)),
            bleed: 0.35 * side,
            bleed_blur: if large > 0.0 {
                (0.35 * side).min(160.0)
            } else {
                0.0
            },
            bleed_opacity: by(0.15, 0.4) * large,
            bleed_white: by(1.0, 0.5),
            bleed_black: by(0.9, 0.125),
            bleed_saturation: by(1.2, 1.0),
            bleed_darkens: by(1.0, 0.0),
            ovalization: if large > 0.0 { 0.5 } else { 0.0 },
            ring_width: 4.0,
            ring_blur: 5.0,
            ring_offset: 8.0,
            ring_opacity: 0.06,
            ring_mask: 1.0,
            shadow_opacity: lerp(0.04, by(0.4, 0.6), large),
            shadow_radius: lerp(4.0, 24.0, large),
            shadow_alpha: 0.3,
            rim_height,
            rim_offset: -rim_height,
            // A light pane needs less of an edge.
            rim_bias: by(0.5, 1.0) * rim_bias,
            rim_spread: by(106.0 * PI / 180.0, 5.0 * PI / 12.0),
            highlight: 1.0,
            highlight_spread: highlight_spread(side),
            // The original takes 4 on dark glass, where white words then fade.
            glow_gain: by(1.67, 2.0),
            ..NONE
        }
    }

    fn clear(side: f32, scale: f32) -> Self {
        let (rim_height, rim_bias) = rim(scale);
        Self {
            inner_amount: -(0.65 * side).min(60.0),
            inner_height: (0.36 * side).min(20.0),
            outer_amount: 0.2 * side,
            outer_height: 0.125 * side,
            blur: 0.75,
            blur_depth: -side / 2.0,
            blur_at0: 1.0,
            blur_at1: 0.5,
            blur_at2: 0.5,
            blur_at3: 1.0,
            face_white: 1.08,
            face_black: 0.125,
            face_saturation: 1.06,
            ring_mask: 0.0,
            shadow_alpha: 0.1,
            rim_height,
            rim_offset: -rim_height,
            rim_bias,
            highlight: 1.0,
            highlight_spread: highlight_spread(side),
            highlight_saturation: 1.3333,
            highlight_gain: 1.2667,
            highlight_lift: 0.2,
            ..NONE
        }
    }

    fn lifted(side: f32, knob: bool, dark: bool, scale: f32) -> Self {
        let by = |lens: f32, other: f32| if knob { other } else { lens };
        Self {
            inner_amount: -(by(0.15, 0.3) * side).min(60.0),
            inner_height: (by(0.1, 0.18) * side).min(20.0),
            face_black: by(0.0, 0.1),
            bleed_darkens: if dark { 0.0 } else { 1.0 },
            ring_width: 4.0,
            ring_blur: 3.0,
            ring_offset: 8.0,
            ring_opacity: by(0.1, if dark { 0.4 } else { 0.15 }),
            ring_mask: 0.0,
            shadow_opacity: by(0.001, 0.0018),
            shadow_radius: 8.0,
            shadow_offset: 7.0,
            rim_amount: 0.5,
            rim_height: 1.0,
            rim_spread: 2.0 * PI / 3.0,
            rim_offset: -2.0 / scale,
            rim_bias: rim(scale).1,
            highlight: 1.0,
            highlight_spread: highlight_spread(side),
            fringe: by(side / 19.0, 0.0),
            fringe_angle: -PI / 12.0,
            fringe_band: 14.0,
            warp_amount: 9.0,
            warp_height: 36.0,
            label_amount: -17.5,
            label_height: 11.2,
            content_amount: by(-0.2 * side, 0.0),
            content_height: by(0.16 * side, 1.0),
            ..NONE
        }
    }

    /// How far around the shape its shadow and hairline reach.
    pub fn outset(&self) -> f32 {
        let shadow = match self.shadow_opacity > 0.002 {
            true => self.shadow_radius * 1.7 + self.shadow_offset,
            false => 0.0,
        };
        let ring = match self.ring_mask < 1.0 && self.ring_opacity > 0.0 {
            true => self.ring_blur * 2.0 + self.ring_offset + self.ring_width,
            false => 0.0,
        };
        shadow.max(ring).max(2.0).ceil()
    }

    /// How far beyond the shape it looks.
    pub fn reach(&self) -> f32 {
        let bleed = if self.bleed_opacity > 0.0 {
            self.bleed
        } else {
            0.0
        };
        let outer = if self.outer_opacity > 0.0 {
            self.outer_amount
        } else {
            0.0
        };
        let blurred = self.blur.max(self.fill_blur).max(self.bleed_blur / 2.0);
        bleed.max(outer) + 2.0 * blurred + 2.0
    }

    /// The softest blur in it.
    pub fn softest(&self) -> f32 {
        let own = self.blur * self.blur_at0.max(self.blur_at2).max(self.blur_at3);
        let fill = if self.fill_normal > 0.0 {
            self.fill_blur
        } else {
            0.0
        };
        let bleed = if self.bleed_opacity > 0.0 {
            self.bleed_blur / 2.0
        } else {
            0.0
        };
        own.max(fill).max(bleed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_button_and_a_menu_have_the_measured_inputs() {
        let button = Recipe::new(Material::Regular, 44.0, false, 2.0, 0.0);
        assert_eq!(button.inner_amount, -22.0);
        assert_eq!(button.inner_height, 11.0);
        assert_eq!(button.bleed_opacity, 0.0);
        assert_eq!(button.shadow_opacity, 0.04);
        let menu = Recipe::new(Material::Regular, 240.0, true, 2.0, 0.0);
        assert_eq!(menu.inner_amount, -60.0);
        assert_eq!(menu.shadow_radius, 24.0);
        assert_eq!(menu.bleed_opacity, 0.4);
        assert_eq!(menu.max_luma, 0.24);
        assert_eq!(menu.softest(), 42.0);
    }

    /// Sharp and bent, the words of a list would show as jagged copies in a button.
    #[test]
    fn words_behind_a_button_are_never_sharp() {
        let button = Recipe::new(Material::Regular, 40.0, false, 1.25, 0.0);
        let shares = [button.blur_at0, button.blur_at1, button.blur_at2];
        assert!(shares.iter().all(|share| button.blur * share >= 3.0));
    }

    #[test]
    fn a_lens_that_lies_down_shows_nothing_of_itself() {
        let flat = Recipe::new(Material::Lens, 32.0, false, 1.0, 0.0);
        assert_eq!(flat, NONE);
        assert_eq!(flat.outset(), 2.0);
        assert_eq!(flat.softest(), 0.0);
        let lifted = Recipe::new(Material::Lens, 32.0, false, 1.0, 1.0);
        assert_eq!(lifted.content_amount, -6.4);
        assert_eq!(lifted.outset(), 18.0);
    }

    /// Both sides read the same numbers by their place, so the names must agree.
    #[test]
    fn the_shader_has_the_same_fields() {
        let shader = include_str!("../../../vendor/gpui_renderer_d3d11/src/glass.hlsl");
        let (_, fields) = shader.split_once("struct Recipe {").unwrap();
        let (fields, _) = fields.split_once("};").unwrap();
        let fields: Vec<&str> = fields
            .lines()
            .filter_map(|line| line.trim().strip_prefix("float ")?.strip_suffix(';'))
            .collect();
        assert_eq!(fields, FIELDS);
    }
}
