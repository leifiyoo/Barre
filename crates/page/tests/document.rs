//! Documents as strangers send them.

use barre_page::{Look, PageError, document};

const LOOK: Look = Look {
    width: 600.0,
    scale: 1.0,
    strip_tracking: false,
};

/// A PDF with a page for each content. It has no table of its objects, so it is one
/// that has to be repaired as well.
fn pdf(size: &str, pages: &[&str]) -> Vec<u8> {
    let kids = (0..pages.len()).map(|place| format!("{} 0 R", 3 + place * 2));
    let kids: Vec<_> = kids.collect();
    let mut file = format!(
        "%PDF-1.4\n1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n\
         2 0 obj\n<< /Type /Pages /Kids [{}] /Count {} >>\nendobj\n",
        kids.join(" "),
        pages.len()
    );
    for (place, content) in pages.iter().enumerate() {
        let number = 3 + place * 2;
        file.push_str(&format!(
            "{number} 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {size}] /Contents {} 0 R >>\nendobj\n\
             {} 0 obj\n<< /Length {} >>\nstream\n{content}\nendstream\nendobj\n",
            number + 1,
            number + 1,
            content.len()
        ));
    }
    file.push_str("trailer\n<< /Root 1 0 R >>\n%%EOF\n");
    file.into_bytes()
}

#[test]
fn each_page_is_drawn_as_wide_as_there_is_room() {
    let file = pdf("300 400", &["1 0 0 rg 0 0 300 400 re f", ""]);
    let first = document(file.clone(), 0, LOOK).unwrap();
    assert_eq!(first.pages, 2);
    assert_eq!((first.bitmap.width, first.bitmap.height), (600, 800));
    assert_eq!(first.bitmap.rgba.len(), 600 * 800 * 4);
    assert_eq!(first.bitmap.rgba[..4], [255, 0, 0, 255]);
    let second = document(file.clone(), 1, LOOK).unwrap();
    assert!(second.bitmap.rgba.iter().all(|part| *part == 255));
    assert_eq!(document(file, 2, LOOK).err(), Some(PageError::Empty));
}

#[test]
fn a_page_of_an_absurd_size_is_small_or_refused() {
    for size in ["1000000 1000000", "1 9000000", "0 0", "-5 10", "1e30 1e30"] {
        if let Ok(sheet) = document(pdf(size, &["0 0 9 9 re f"]), 0, LOOK) {
            let pixels = sheet.bitmap.width * sheet.bitmap.height;
            assert!(pixels > 0 && pixels <= 8_100_000, "{size}");
        }
    }
}

/// The renderer panics on a longer one, and no graphics card takes it.
#[test]
fn a_long_thin_page_is_drawn_smaller() {
    let look = Look { scale: 2.0, ..LOOK };
    let sheet = document(pdf("10 10000", &["0 0 9 9 re f"]), 0, look).unwrap();
    assert!((16_000..=16_384).contains(&sheet.bitmap.height));
}

#[test]
fn a_damaged_pdf_is_an_error() {
    let whole = pdf("300 400", &["0 0 9 9 re f"]);
    assert_eq!(
        document(b"%PDF-1.7 and nothing else".to_vec(), 0, LOOK).err(),
        Some(PageError::Damaged)
    );
    for end in (0..whole.len()).step_by(37) {
        // Whatever comes back, it does not panic.
        let _ = document(whole[..end].to_vec(), 0, LOOK);
    }
}

#[test]
fn a_text_is_one_page() {
    let sheet = document("Grüße\n<b>1</b>".into(), 0, LOOK).unwrap();
    assert_eq!((sheet.pages, sheet.bitmap.width), (1, 600));
    assert_eq!(
        document("Grüße".into(), 1, LOOK).err(),
        Some(PageError::Empty)
    );
    assert!(sheet.bitmap.rgba.iter().any(|part| *part < 100));
    assert_eq!(
        document(b"PK\x03\x04\0".to_vec(), 0, LOOK).err(),
        Some(PageError::Unknown)
    );
}
