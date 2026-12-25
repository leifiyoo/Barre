//! Small views of the attached pictures.

use std::sync::Arc;

use barre_core::mime::{Attachment, Preview, Risk, preview};
use barre_core::protocol::{Command, Ticket};
use gpui::{Context, RenderImage};

use super::Composer;
use crate::model::Model;

/// Each is held in memory, so a mail with hundreds of photos shows only the first.
const MOST: usize = 24;

/// Of one new file. `ticket` is what the picture is asked for with.
pub(super) struct Thumb {
    ticket: Option<Ticket>,
    pub picture: Option<Arc<RenderImage>>,
}

/// Pictures of the files that a stored mail already has, if it is open.
pub(super) fn kept(files: &[Attachment], model: &Model) -> Vec<Option<Arc<RenderImage>>> {
    let of = |file: &Attachment| model.pictures.get(&format!("part:{}", file.part)).cloned();
    files.iter().map(of).collect()
}

fn is_picture(name: &str, mime: &str) -> bool {
    let file = Attachment {
        part: 0,
        name: name.into(),
        mime: mime.into(),
        size: 0,
        risk: Risk::Normal,
    };
    matches!(preview(&file), Some(Preview::Picture))
}

impl Composer {
    /// Asks for the pictures of the files that were added.
    pub(super) fn ask_thumbs(&mut self, cx: &mut Context<Self>) {
        for place in self.thumbs.len()..self.files.len() {
            let Some(file) = self.files.get(place) else {
                break;
            };
            let asked = self
                .thumbs
                .iter()
                .filter(|one| one.ticket.is_some())
                .count();
            let ticket = (asked < MOST && is_picture(&file.name, &file.mime)).then(|| {
                let file = file.bytes.clone();
                self.model.update(cx, |model, _| {
                    let ticket = model.next_ticket();
                    model.send(Command::Thumbnail(ticket, file));
                    ticket
                })
            });
            self.thumbs.push(Thumb {
                ticket,
                picture: None,
            });
        }
    }

    /// The engine read one.
    pub fn thumbnail(&mut self, ticket: Ticket, picture: Arc<RenderImage>, cx: &mut Context<Self>) {
        let asked = self.thumbs.iter_mut();
        if let Some(thumb) = { asked }.find(|one| one.ticket == Some(ticket)) {
            thumb.picture = Some(picture);
            cx.notify();
        }
    }
}

#[cfg(test)]
mod tests {
    use barre_core::mime::DraftFile;
    use gpui::TestAppContext;

    use crate::composer::tests::composer;
    use crate::demo::DemoState;
    use crate::shell::tests::open;

    #[gpui::test]
    fn a_picture_shows_and_a_broken_one_does_not(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        cx.simulate_keystrokes("c");
        let writing = composer(&shell, cx).unwrap();
        let mut png = std::io::Cursor::new(Vec::new());
        image::RgbImage::from_pixel(2, 2, image::Rgb([200; 3]))
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        let file = |name: &str, bytes: Vec<u8>| DraftFile {
            name: name.into(),
            mime: "image/png".into(),
            bytes,
        };
        let files = vec![
            file("a.png", png.into_inner()),
            file("b.png", b"broken".to_vec()),
        ];
        writing.update(cx, |composer, cx| {
            composer.attach_from(move |_| Ok(files), cx);
        });
        cx.run_until_parked();
        writing.read_with(cx, |composer, _| {
            let shown: Vec<_> = composer
                .thumbs
                .iter()
                .map(|one| one.picture.is_some())
                .collect();
            assert_eq!(shown, [true, false]);
        });
    }
}
