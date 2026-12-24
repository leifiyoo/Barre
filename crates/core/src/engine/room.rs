//! How much the pictures of one mail may take. A file of a few kilobytes can be a
//! picture of 64 MB, and a mail can bring a hundred of them.

use std::sync::atomic::{AtomicU64, Ordering};

use barre_mime::Bitmap;

/// Room for about 30 photos. The tests get by with less.
const MOST: u64 = if cfg!(test) { 1 } else { 400 } * 1024 * 1024;

/// What is left for the open mail.
pub(super) struct Room(AtomicU64);

impl Room {
    pub fn new() -> Self {
        Self(AtomicU64::new(MOST))
    }

    /// False if the picture is too large for what is left. A smaller one may still
    /// fit.
    pub fn take(&self, picture: &Bitmap) -> bool {
        let size = picture.rgba.len() as u64;
        let less = |left: u64| left.checked_sub(size);
        let taken = self
            .0
            .try_update(Ordering::Relaxed, Ordering::Relaxed, less);
        taken.is_ok()
    }
}
