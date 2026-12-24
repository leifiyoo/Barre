//! Which attachments Barre shows without another program.

use serde::{Deserialize, Serialize};

use crate::{Attachment, Bitmap, Risk, name_risk};

/// A larger file does not fit through the pipe to the worker together with its mail.
const LARGEST: u64 = 24 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preview {
    Picture,
    /// A PDF or a text, page by page.
    Document,
}

/// One page of a document.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sheet {
    pub bitmap: Bitmap,
    /// How many the document has.
    pub pages: u32,
}

/// Many programs send files without a useful type, so the name counts as well. A
/// wrong guess does no harm: the worker looks at the content.
pub fn preview(file: &Attachment) -> Option<Preview> {
    if file.size > LARGEST
        || file.risk == Risk::Executable
        || name_risk(&file.name) == Risk::Executable
    {
        return None;
    }
    let ending = file.name.rsplit_once('.').map_or("", |(_, ending)| ending);
    let kind = file.mime.to_ascii_lowercase();
    match (kind.as_str(), ending.to_ascii_lowercase().as_str()) {
        (_, "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp")
        | ("image/png" | "image/jpeg" | "image/gif" | "image/webp" | "image/bmp", _) => {
            Some(Preview::Picture)
        }
        (_, "pdf" | "txt" | "csv" | "md" | "log")
        | ("application/pdf" | "text/plain" | "text/csv" | "text/markdown", _) => {
            Some(Preview::Document)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, mime: &str) -> Attachment {
        Attachment {
            part: 2,
            name: name.into(),
            mime: mime.into(),
            size: 1_000,
            risk: Risk::Normal,
        }
    }

    #[test]
    fn the_name_or_the_type_is_enough() {
        for (name, mime, wanted) in [
            ("a.PNG", "application/octet-stream", Some(Preview::Picture)),
            ("photo", "Image/JPEG", Some(Preview::Picture)),
            ("a.pdf", "application/octet-stream", Some(Preview::Document)),
            ("notes", "text/plain", Some(Preview::Document)),
            ("a.docx", "application/zip", None),
            ("a.svg", "image/svg+xml", None),
            ("a.html", "text/html", None),
            ("", "", None),
        ] {
            assert_eq!(preview(&file(name, mime)), wanted, "{name} {mime}");
        }
    }

    #[test]
    fn programs_and_huge_files_are_not_looked_at() {
        assert_eq!(preview(&file("photo.png.exe", "image/png")), None);
        let mut huge = file("a.pdf", "application/pdf");
        huge.size = LARGEST + 1;
        assert_eq!(preview(&huge), None);
    }
}
