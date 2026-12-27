//! What a renderer of GPUI needs for glass, whatever draws it: where the panes are in a
//! scene, what moves as one, and the numbers for the shader. Each of our patched
//! renderers in `vendor` has only the passes of its graphics interface.

mod moved;
mod panes;
mod params;

pub use moved::Drawn;
pub use panes::{Glass, Stop, find, has_own};
pub use params::{Area, MOST_LEVELS, Params, STEP, room};
