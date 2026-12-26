//! The least of PDF that shows pictures on pages of A4.

use std::io::Write;

use miniz_oxide::deflate::compress_to_vec_zlib;

use super::{Part, Picture};

/// A4 and the margin around the sheet, in points: 15 mm.
const PAGE: (f64, f64) = (595.28, 841.89);
const MARGIN: f64 = 42.52;

/// `None` if a part does not fit its picture, or there is no page.
pub fn document(
    pictures: &[Picture<'_>],
    size: (u32, u32),
    sheets: &[Vec<Part>],
) -> Option<Vec<u8>> {
    if sheets.is_empty() {
        return None;
    }
    let scale = (PAGE.0 - 2.0 * MARGIN) / f64::from(size.0.max(1));
    // Object 1 is the catalog and 2 the list of pages.
    let mut objects: Vec<Vec<u8>> = vec![Vec::new(), Vec::new()];
    let mut pages = Vec::new();
    for sheet in sheets {
        let mut drawing = String::new();
        let mut names = String::new();
        for (at, part) in sheet.iter().enumerate() {
            objects.push(image(pictures.get(part.picture)?, part)?);
            names.push_str(&format!("/I{at} {} 0 R ", objects.len()));
            let width = f64::from(size.0) * scale;
            let height = f64::from(part.height) * scale;
            let bottom = PAGE.1 - MARGIN - f64::from(part.top) * scale - height;
            drawing.push_str(&format!(
                "q {width:.2} 0 0 {height:.2} {MARGIN:.2} {bottom:.2} cm /I{at} Do Q\n"
            ));
        }
        objects.push(stream("", drawing.as_bytes()));
        let drawn = objects.len();
        objects.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] \
                 /Contents {drawn} 0 R /Resources << /XObject << {names}>> >> >>",
                PAGE.0, PAGE.1
            )
            .into_bytes(),
        );
        pages.push(format!("{} 0 R", objects.len()));
    }
    let list = format!(
        "<< /Type /Pages /Count {} /Kids [{}] >>",
        pages.len(),
        pages.join(" ")
    );
    *objects.get_mut(0)? = b"<< /Type /Catalog /Pages 2 0 R >>".to_vec();
    *objects.get_mut(1)? = list.into_bytes();
    write(&objects)
}

/// The rows of a part, on white, without the alpha.
fn image(picture: &Picture<'_>, part: &Part) -> Option<Vec<u8>> {
    let line = (picture.width as usize).checked_mul(4)?;
    let start = (part.from as usize).checked_mul(line)?;
    let length = (part.rows as usize).checked_mul(line)?;
    let rows = picture.rgba.get(start..start.checked_add(length)?)?;
    let mut colors = Vec::with_capacity(rows.len() / 4 * 3);
    for &[red, green, blue, alpha] in rows.as_chunks::<4>().0 {
        let on_white = |color: u8| {
            let [color, alpha] = [color, alpha].map(u32::from);
            ((color * alpha + 255 * (255 - alpha)) / 255) as u8
        };
        colors.extend([on_white(red), on_white(green), on_white(blue)]);
    }
    let about = format!(
        "/Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB \
         /BitsPerComponent 8 /Filter /FlateDecode ",
        picture.width, part.rows
    );
    Some(stream(&about, &compress_to_vec_zlib(&colors, 6)))
}

fn stream(about: &str, bytes: &[u8]) -> Vec<u8> {
    let mut object = format!("<< {about}/Length {} >>\nstream\n", bytes.len()).into_bytes();
    object.extend_from_slice(bytes);
    object.extend_from_slice(b"\nendstream");
    object
}

/// The objects, numbered from 1, and the table of where each begins.
fn write(objects: &[Vec<u8>]) -> Option<Vec<u8>> {
    let mut file = b"%PDF-1.5\n".to_vec();
    let mut starts = Vec::new();
    for (at, object) in objects.iter().enumerate() {
        starts.push(file.len());
        writeln!(file, "{} 0 obj", at + 1).ok()?;
        file.extend_from_slice(object);
        file.extend_from_slice(b"\nendobj\n");
    }
    let table = file.len();
    let count = objects.len() + 1;
    write!(file, "xref\n0 {count}\n0000000000 65535 f \n").ok()?;
    for start in starts {
        writeln!(file, "{start:010} 00000 n ").ok()?;
    }
    write!(
        file,
        "trailer\n<< /Size {count} /Root 1 0 R >>\nstartxref\n{table}\n%%EOF\n"
    )
    .ok()?;
    Some(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(rows: u32) -> Part {
        Part {
            picture: 0,
            from: 0,
            rows,
            top: 0,
            height: rows,
        }
    }

    #[test]
    fn each_sheet_is_a_page_and_parts_stay_in_their_picture() {
        let rgba = [0; 4 * 4];
        let picture = [Picture {
            width: 2,
            rgba: &rgba,
        }];
        let sheets = [vec![part(2)], vec![part(1)]];
        let file = document(&picture, (2, 3), &sheets).unwrap();
        let text = String::from_utf8_lossy(&file);
        assert!(text.starts_with("%PDF-") && text.ends_with("%%EOF\n"));
        assert!(text.contains("/Count 2"));
        assert!(document(&picture, (2, 3), &[vec![part(3)]]).is_none());
        assert!(document(&picture, (2, 3), &[]).is_none());
    }
}
