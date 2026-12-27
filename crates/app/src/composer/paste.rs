//! `Ctrl V` with copied files or a picture, such as a screenshot, attaches them.

use barre_i18n::{t, tf};
use std::io::Cursor;

use barre_core::mime::DraftFile;
use gpui::{ClipboardEntry, Context, Image, ImageFormat};

use super::{Composer, attach};

impl Composer {
    /// Takes the paste if there are files or a picture and no text. Text is
    /// pasted by the field, as always.
    pub(super) fn paste_image(&mut self, cx: &mut Context<Self>) {
        let Some(clipboard) = cx.read_from_clipboard() else {
            return;
        };
        let entries = clipboard.into_entries();
        let mut entries: Vec<_> = entries.collect();
        if entries
            .iter()
            .any(|entry| matches!(entry, ClipboardEntry::String(_)))
        {
            return;
        }
        let paths = entries.iter().find_map(|entry| match entry {
            ClipboardEntry::ExternalPaths(paths) => Some(paths.paths().to_vec()),
            _ => None,
        });
        if let Some(paths) = paths {
            cx.stop_propagation();
            self.attach(paths, cx);
            return;
        }
        let image = entries.drain(..).find_map(|entry| match entry {
            ClipboardEntry::Image(image) => Some(image),
            _ => None,
        });
        let Some(image) = image else {
            return;
        };
        cx.stop_propagation();
        self.pasted += 1;
        let name = match self.pasted {
            1 => t("Image").to_owned(),
            count => tf("Image {n}", &[("n", &count.to_string())]),
        };
        self.attach_from(move |used| pasted(image, &name, used), cx);
    }
}

/// Windows offers a screenshot as a bitmap, which is many times the size of a
/// PNG. Runs off the UI thread.
fn pasted(image: Image, name: &str, used: u64) -> Result<Vec<DraftFile>, String> {
    let (bytes, mime, ending) = match image.format {
        ImageFormat::Png => (image.bytes, "image/png", "png"),
        ImageFormat::Jpeg => (image.bytes, "image/jpeg", "jpg"),
        ImageFormat::Gif => (image.bytes, "image/gif", "gif"),
        ImageFormat::Webp => (image.bytes, "image/webp", "webp"),
        ImageFormat::Svg => (image.bytes, "image/svg+xml", "svg"),
        ImageFormat::Bmp => (to_png(&image.bytes)?, "image/png", "png"),
        _ => return Err(t("This picture cannot be pasted. Attach it as a file.").into()),
    };
    if used.saturating_add(bytes.len() as u64) > attach::MOST_BYTES {
        return Err(t(attach::TOO_LARGE).into());
    }
    Ok(vec![DraftFile {
        name: format!("{name}.{ending}"),
        mime: mime.into(),
        bytes,
    }])
}

fn to_png(bitmap: &[u8]) -> Result<Vec<u8>, String> {
    let unreadable = |_| t("The picture could not be read.").to_owned();
    let picture =
        image::load_from_memory_with_format(bitmap, image::ImageFormat::Bmp).map_err(unreadable)?;
    let mut png = Cursor::new(Vec::new());
    picture
        .write_to(&mut png, image::ImageFormat::Png)
        .map_err(unreadable)?;
    Ok(png.into_inner())
}

#[cfg(test)]
mod tests {
    use gpui::{ClipboardItem, ExternalPaths, TestAppContext};

    use super::*;
    use crate::composer::tests::composer;
    use crate::demo::DemoState;
    use crate::shell::tests::open;

    /// One white pixel.
    fn bitmap() -> Vec<u8> {
        let mut bmp = Cursor::new(Vec::new());
        let white = image::RgbImage::from_pixel(1, 1, image::Rgb([255; 3]));
        white.write_to(&mut bmp, image::ImageFormat::Bmp).unwrap();
        bmp.into_inner()
    }

    #[test]
    fn a_bitmap_goes_along_as_a_png() {
        let image = Image::from_bytes(ImageFormat::Bmp, bitmap());
        let files = pasted(image, "Image", 0).unwrap();
        assert_eq!(files[0].name, "Image.png");
        assert!(files[0].bytes.starts_with(b"\x89PNG"));
    }

    #[test]
    fn a_broken_or_too_large_picture_is_named() {
        let broken = Image::from_bytes(ImageFormat::Bmp, b"BM".to_vec());
        assert!(pasted(broken, "Image", 0).is_err());
        let image = Image::from_bytes(ImageFormat::Png, vec![0; 2]);
        let error = pasted(image, "Image", attach::MOST_BYTES - 1).unwrap_err();
        assert!(error.contains("18 MB"), "{error}");
    }

    #[gpui::test]
    fn a_copied_picture_is_attached_and_text_is_pasted(cx: &mut TestAppContext) {
        let (shell, cx) = open(DemoState::Normal, cx);
        cx.simulate_keystrokes("c");
        let composer = composer(&shell, cx).unwrap();
        let image = Image::from_bytes(ImageFormat::Bmp, bitmap());
        cx.write_to_clipboard(ClipboardItem::new_image(&image));
        cx.simulate_keystrokes("ctrl-v ctrl-v");
        cx.run_until_parked();
        composer.read_with(cx, |composer, _| {
            let names: Vec<_> = composer.files.iter().map(|file| &file.name).collect();
            assert_eq!(names, ["Image.png", "Image 2.png"]);
        });
        cx.write_to_clipboard(ClipboardItem::new_string("mia@example.com".into()));
        cx.simulate_keystrokes("ctrl-v");
        composer.read_with(cx, |composer, cx| {
            assert_eq!(composer.to.read(cx).value(), "mia@example.com");
            assert_eq!(composer.files.len(), 2);
        });
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("plan.txt");
        std::fs::write(&file, "soon").unwrap();
        let entry = ClipboardEntry::ExternalPaths(ExternalPaths(vec![file].into()));
        cx.write_to_clipboard(ClipboardItem {
            entries: vec![entry],
        });
        cx.simulate_keystrokes("ctrl-v");
        cx.run_until_parked();
        composer.read_with(cx, |composer, _| assert_eq!(composer.files.len(), 3));
    }
}
