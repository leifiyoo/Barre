//! What Barre and its worker process say to each other.
//!
//! The worker reads mail and pictures from strangers in a sandbox. Barre asks,
//! the worker answers, one frame each.

mod protocol;
mod serve;

pub use barre_page::{Look, PageError};

pub use protocol::{
    FrameError, LARGEST_FRAME, LARGEST_ICONS, LARGEST_MESSAGE, Request, Response, read, write,
};
pub use serve::serve;
