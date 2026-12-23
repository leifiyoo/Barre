//! Small pieces that several screens use.

mod avatar;
mod bits;
mod host;
mod keyboard;

pub use avatar::avatar;
pub use bits::{icon_button, pill_button, primary_button};
pub use host::short_host;
pub use keyboard::by_keyboard;
