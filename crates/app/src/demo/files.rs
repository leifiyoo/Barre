//! What is in the attached files. They are ours, except for what the user attached.

use std::sync::Arc;

use barre_core::mime::{Preview, Risk, decode_image, preview};
use barre_core::protocol::{Event, MOST_PAGES, MessageId};

use super::fixtures::Mail;
use super::painter::Pages;
use super::world::World;

const FILES: [(&str, &str, &[u8]); 7] = [
    (
        "samples.pdf",
        "application/pdf",
        include_bytes!("../../assets/demo/samples.pdf"),
    ),
    (
        "invoice-2041.pdf",
        "application/pdf",
        include_bytes!("../../assets/demo/invoice-2041.pdf"),
    ),
    (
        "greens.png",
        "image/png",
        include_bytes!("../../assets/demo/greens.png"),
    ),
    (
        "ridge.png",
        "image/png",
        include_bytes!("../../assets/demo/ridge.png"),
    ),
    (
        "terrace.png",
        "image/png",
        include_bytes!("../../assets/demo/terrace.png"),
    ),
    (
        "wall.png",
        "image/png",
        include_bytes!("../../assets/demo/wall.png"),
    ),
    (
        "packing-list.txt",
        "text/plain",
        b"Packing list\n\nBoots\nMap\nThermos\nHead torch, new batteries\nCards\n",
    ),
];

fn content(name: &str) -> Option<&'static [u8]> {
    let (_, _, bytes) = FILES.iter().find(|(one, _, _)| *one == name)?;
    Some(*bytes)
}

impl Mail {
    /// Attaches one of the files above.
    pub fn with(self, name: &str) -> Self {
        match FILES.iter().find(|(one, _, _)| *one == name) {
            Some((_, mime, bytes)) => self.file(name, mime, bytes.len() as u64, Risk::Normal),
            None => self,
        }
    }
}

impl World {
    /// Pictures, and the first page of each document.
    pub(super) fn send_previews(&self, id: MessageId) {
        let Some(mail) = self.find(id) else { return };
        for file in &mail.message.attachments {
            let Some(bytes) = content(&file.name) else {
                continue;
            };
            match preview(file) {
                Some(Preview::Picture) => {
                    if let Ok(picture) = decode_image(bytes) {
                        let key = format!("part:{}", file.part);
                        self.emit(Event::Image(id, key, Arc::new(picture)));
                    }
                }
                Some(Preview::Document) => self.draw_pages(id, file.part, bytes, 0..1),
                None => {}
            }
        }
    }

    pub(super) fn send_pages(&self, id: MessageId, part: u32) {
        let files = self.find(id).map(|mail| &mail.message.attachments);
        let file = files.and_then(|files| files.iter().find(|file| file.part == part));
        if let Some(bytes) = file.and_then(|file| content(&file.name)) {
            self.draw_pages(id, part, bytes, 1..MOST_PAGES);
        }
    }

    fn draw_pages(&self, id: MessageId, part: u32, file: &[u8], numbers: std::ops::Range<u32>) {
        if let Some(painter) = &self.painter {
            painter.draw(Pages {
                id,
                part,
                file: file.to_vec(),
                numbers,
                size: self.page_size,
            });
        }
    }
}
