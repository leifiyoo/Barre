//! The message in the reader and its pictures.

use std::rc::Rc;
use std::sync::Arc;

use barre_core::protocol::MessageId;
use gpui::RenderImage;

use super::Model;

impl Model {
    pub fn close(&mut self) {
        self.open = None;
        self.opened = None;
        self.conversation = Rc::default();
        self.open_row = None;
        self.images_wanted = false;
        self.unused
            .extend(self.pictures.drain().map(|(_, picture)| picture));
    }

    /// Keeps a picture if its message is still open.
    pub fn add_picture(&mut self, id: MessageId, key: String, picture: Arc<RenderImage>) {
        if self.open == Some(id) && !self.locked {
            self.unused.extend(self.pictures.insert(key, picture));
        } else {
            self.unused.push(picture);
        }
    }

    /// Pictures that nobody shows any more.
    pub fn take_unused_pictures(&mut self) -> Vec<Arc<RenderImage>> {
        std::mem::take(&mut self.unused)
    }
}
