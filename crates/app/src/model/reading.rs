//! The message in the reader and its pictures.

use std::rc::Rc;
use std::sync::Arc;

use barre_core::mime::{PageLine, PageLink};
use barre_core::protocol::MessageId;
use gpui::RenderImage;

use super::{Model, Tile};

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
    pub tiles: Vec<Tile>,
    pub width: f32,
    pub height: f32,
    pub links: Vec<PageLink>,
    /// What can be marked on it.
    pub lines: Arc<[PageLine]>,
    /// Some pictures were not loaded.
    pub incomplete: bool,
}

/// An attached document. Its pages are among the pictures of the message.
#[derive(Default)]
pub struct Document {
    pub pages: u32,
    /// Why it cannot be shown.
    pub refused: Option<String>,
    /// The user asked for all pages.
    pub all: bool,
}

fn sheet_key(part: u32, number: u32) -> String {
    format!("part:{part}/{number}")
}

impl Model {
    /// The sent mail in the open conversation that waits for an answer.
    pub fn unanswered(&self) -> Option<MessageId> {
        let open = self.open?;
        let listed = self.rows.iter().filter(|row| row.id == open);
        let mut all = self.conversation.iter().chain(listed);
        all.find(|row| row.unanswered).map(|row| row.id)
    }

    pub fn close(&mut self) {
        self.close_summary();
        self.open = None;
        self.opened = None;
        self.conversation = Rc::default();
        self.open_row = None;
        self.not_opened = None;
        self.images_wanted = false;
        self.as_text = false;
        self.documents.clear();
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

    /// Keeps a page of a document if its message is still open. Without a picture it
    /// is the reason why there is none.
    pub fn add_sheet(
        &mut self,
        id: MessageId,
        part: u32,
        number: u32,
        sheet: Result<(Arc<RenderImage>, u32), String>,
    ) {
        if self.open != Some(id) || self.locked {
            self.unused.extend(sheet.ok().map(|(picture, _)| picture));
            return;
        }
        let document = self.documents.entry(part).or_default();
        match sheet {
            Ok((picture, pages)) => {
                document.pages = pages;
                self.add_picture(id, sheet_key(part, number), picture);
            }
            // The pages before it stay.
            Err(reason) if number == 0 => document.refused = Some(reason),
            Err(_) => {}
        }
    }

    pub fn sheet(&self, part: u32, number: u32) -> Option<Arc<RenderImage>> {
        self.pictures.get(&sheet_key(part, number)).cloned()
    }

    /// Shows a page if its message is still open.
    pub fn add_page(&mut self, id: MessageId, sheet: Option<Sheet>) {
        if self.open == Some(id) && !self.locked {
            self.set_design(sheet.map_or(Design::None, |sheet| Design::Drawn(Rc::new(sheet))));
        } else {
            self.unused
                .extend(sheet.iter().flat_map(|it| &it.tiles).filter_map(Tile::rest));
        }
    }

    pub(super) fn set_design(&mut self, design: Design) {
        if let Design::Drawn(old) = std::mem::replace(&mut self.design, design) {
            self.unused.extend(old.tiles.iter().filter_map(Tile::rest));
        }
    }

    /// Pictures that nobody shows any more.
    pub fn take_unused_pictures(&mut self) -> Vec<Arc<RenderImage>> {
        std::mem::take(&mut self.unused)
    }
}
