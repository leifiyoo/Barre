//! Finds a newer version of Barre and gets its installer. Nothing is installed
//! that the key of the maker did not sign.

mod download;
mod release;
mod tag;

use thiserror::Error;

pub use barre_net::Web;
pub use download::{Source, check, clear, download};
pub use release::{Release, Version};
pub use tag::{Tag, newest};

#[derive(Debug, Error)]
pub enum UpdateError {
    #[error("The update server did not answer.")]
    NoAnswer,
    #[error("This version is no longer offered.")]
    Gone,
    #[error("The update is not signed by the makers of Barre, so it was not used.")]
    NotGenuine,
    #[error("The update server sent something that Barre cannot read.")]
    Unreadable,
    #[error("The update could not be saved: {0}")]
    NotSaved(#[from] std::io::Error),
}

#[cfg(test)]
mod tests;
