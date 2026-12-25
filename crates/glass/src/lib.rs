//! Liquid Glass: how a pane bends, blurs and tones what is behind it.
//!
//! A port of the optics of Glass-HQ/liquid-glass (MIT, see `LICENSE-GLASS-HQ`), which
//! follow QuartzCore as documented by ktiays in IPR (MIT). The app
//! paints an element with a [`Fill`]. The renderer finds it there and turns it into a
//! [`Recipe`] for its shader.

mod color;
mod mark;
mod recipe;

pub use color::{Matrix, tint_matrix, tone_matrix};
pub use mark::{Fill, Material, Pane};
pub use recipe::{FIELDS, Recipe};
