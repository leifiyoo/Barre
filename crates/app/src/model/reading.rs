//! The message in the reader and its pictures.

use std::rc::Rc;
use std::sync::Arc;

use barre_core::mime::PageLink;
use barre_core::protocol::MessageId;
use gpui::RenderImage;

use super::Model;

/// What there is of the design of the open message.
#[derive(Default)]
pub enum Design {
    /// It has none, or it cannot be drawn. There is only text.
    #[default]
    None,
    /// The engine draws it.
    Coming,
    Drawn(Rc<Sheet>),
}

/// A drawn message.
pub struct Sheet {
    /// From top to bottom, because one picture has a largest size.
    pub tiles: Vec<Arc<RenderImage>>,
    pub width: f32,
    pub height: f32,
    pub links: Vec<PageLink>,
    /// Some pictures were not loaded.
    pub incomplete: bool,
}

impl Model {
    pub fn close(&mut self) {
        self.open = None;
        self.opened = None;
        self.conversation = Rc::default();
        self.open_row = None;
        self.images_wanted = false;
        self.as_text = false;
        self.set_design(Design::None);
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

    /// Shows a page if its message is still open.
    pub fn add_page(&mut self, id: MessageId, sheet: Option<Sheet>) {
        if self.open == Some(id) && !self.locked {
            self.set_design(sheet.map_or(Design::None, |sheet| Design::Drawn(Rc::new(sheet))));
        } else {
            self.unused
                .extend(sheet.into_iter().flat_map(|it| it.tiles));
        }
    }

    pub(super) fn set_design(&mut self, design: Design) {
        if let Design::Drawn(old) = std::mem::replace(&mut self.design, design) {
            self.unused.extend(old.tiles.iter().cloned());
        }
    }

    /// Pictures that nobody shows any more.
    pub fn take_unused_pictures(&mut self) -> Vec<Arc<RenderImage>> {
        std::mem::take(&mut self.unused)
    }
}
