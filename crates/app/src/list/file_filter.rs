//! Which files the list shows.

use barre_core::protocol::AttachmentRow;
use barre_i18n::key;

/// What the list of files can be narrowed to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    All,
    Images,
    Documents,
    Other,
}

pub(super) const KINDS: [(Kind, &str); 4] = [
    (Kind::All, key("All")),
    (Kind::Images, key("Images")),
    (Kind::Documents, key("Docs")),
    (Kind::Other, key("Other")),
];

const IMAGES: [&str; 9] = [
    "png", "jpg", "jpeg", "gif", "webp", "heic", "bmp", "tif", "tiff",
];
const DOCUMENTS: [&str; 15] = [
    "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "odt", "ods", "odp", "txt", "md", "rtf",
    "csv", "pages",
];

/// The type that the sender claims is often only "a file", so the end of the
/// name counts too.
pub(super) fn kind_of(file: &AttachmentRow) -> Kind {
    let end = file
        .name
        .rsplit_once('.')
        .map(|(_, end)| end.to_lowercase());
    let ends_like = |all: &[&str]| end.as_deref().is_some_and(|end| all.contains(&end));
    let mime = file.mime.as_str();
    if mime.starts_with("image/") || ends_like(&IMAGES) {
        Kind::Images
    } else if mime == "application/pdf" || mime.starts_with("text/") || ends_like(&DOCUMENTS) {
        Kind::Documents
    } else {
        Kind::Other
    }
}

/// The places of the files of this kind that have every word in their name or
/// sender.
pub(super) fn matching(files: &[AttachmentRow], words: &str, kind: Kind) -> Vec<usize> {
    let words: Vec<_> = words.split_whitespace().map(str::to_lowercase).collect();
    let fits = |file: &AttachmentRow| {
        if kind != Kind::All && kind_of(file) != kind {
            return false;
        }
        if words.is_empty() {
            return true;
        }
        let text = format!("{}\n{}\n{}", file.name, file.from, file.address).to_lowercase();
        words.iter().all(|word| text.contains(word))
    };
    let all = files.iter().enumerate();
    all.filter(|(_, file)| fits(file))
        .map(|(at, _)| at)
        .collect()
}

#[cfg(test)]
mod tests {
    use barre_core::protocol::MessageId;

    use super::*;

    fn file(name: &str, mime: &str, from: &str) -> AttachmentRow {
        AttachmentRow {
            message: MessageId(1),
            part: 2,
            name: name.into(),
            mime: mime.into(),
            size: 1,
            from: from.into(),
            address: format!("{}@example.com", from.to_lowercase()),
            subject: "Invoice".into(),
            date: 0,
        }
    }

    #[test]
    fn files_are_found_by_name_sender_and_kind() {
        let files = [
            file("Plan.PDF", "application/octet-stream", "Mia"),
            file("ridge.jpg", "application/octet-stream", "Jonas"),
            file("backup.zip", "application/zip", "Mia"),
        ];
        assert_eq!(matching(&files, "", Kind::All), [0, 1, 2]);
        assert_eq!(matching(&files, "", Kind::Documents), [0]);
        assert_eq!(matching(&files, "", Kind::Images), [1]);
        assert_eq!(matching(&files, "", Kind::Other), [2]);
        assert_eq!(matching(&files, "mia@ plan", Kind::All), [0]);
        assert_eq!(matching(&files, "MIA", Kind::Other), [2]);
        assert!(matching(&files, "invoice", Kind::All).is_empty());
    }
}
