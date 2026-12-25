//! Small pieces that several screens use.

mod avatar;
mod bits;
mod floating;
mod gradient;
mod host;
mod keyboard;
mod lens;
mod scene;
mod segments;
mod switch;

pub use avatar::{Faces, avatar};
pub use bits::{
    field, icon_button, menu_icon, plain_button, primary_button, quiet_button, title, wide_button,
};
pub use floating::floating;
pub use host::short_host;
pub use keyboard::by_keyboard;
pub use scene::{Scene, scene};
pub use segments::segments;
pub use switch::switch;
