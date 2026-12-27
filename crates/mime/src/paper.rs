//! Cuts long pictures of a mail into sheets of paper.

use serde::{Deserialize, Serialize};

use crate::Bitmap;

/// A mail can be very long, and nobody wants a ream of it by accident.
const MOST_SHEETS: usize = 100;
/// So many equal rows are taken for the space between two lines.
const GAP: u32 = 4;

/// Width and height of the room on a sheet of A4 inside margins of 15 mm. The
/// preview and the printer cut the pages with the same shape, so that a page
/// number means the same in both.
pub const ROOM: (u32, u32) = (180, 267);

/// Rows of one picture and where they go on a sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Slice {
    pub picture: usize,
    pub from: u32,
    pub rows: u32,
    /// From the top of the sheet, in the units of the sheet.
    pub top: u32,
    pub height: u32,
}

/// The pictures one below the other on sheets of `width` by `height`, each as
/// wide as the sheet. A sheet ends between two lines of text if it can.
pub fn sheets(pictures: &[Bitmap], width: u32, height: u32) -> Vec<Vec<Slice>> {
    let mut all = Vec::new();
    let mut sheet = Vec::new();
    let mut top = 0;
    for (picture, bitmap) in pictures.iter().enumerate() {
        if bitmap.width == 0 || width == 0 {
            continue;
        }
        let zoom = f64::from(width) / f64::from(bitmap.width);
        let mut from = 0;
        while from < bitmap.height && all.len() < MOST_SHEETS {
            let room = height.saturating_sub(top);
            let fit = (f64::from(room) / zoom) as u32;
            if fit == 0 {
                // Not even one row fits on an empty sheet.
                if sheet.is_empty() {
                    return all;
                }
                all.push(std::mem::take(&mut sheet));
                top = 0;
                continue;
            }
            let rest = bitmap.height - from;
            let rows = match rest <= fit {
                true => rest,
                false => cut(bitmap, from, fit),
            };
            let tall = ((f64::from(rows) * zoom).round() as u32).clamp(1, room);
            sheet.push(Slice {
                picture,
                from,
                rows,
                top,
                height: tall,
            });
            from += rows;
            top += tall;
            if rest > fit {
                all.push(std::mem::take(&mut sheet));
                top = 0;
            }
        }
    }
    if !sheet.is_empty() && all.len() < MOST_SHEETS {
        all.push(sheet);
    }
    all
}

/// How many of the `fit` rows after `from` go on this sheet. Looks in the lower
/// quarter for a row of one color, then for rows that repeat, as they do beside a
/// frame.
fn cut(bitmap: &Bitmap, from: u32, fit: u32) -> u32 {
    let row = |number: u32| {
        let length = bitmap.width as usize * 4;
        let start = number as usize * length;
        bitmap.rgba.get(start..start + length)
    };
    let lower = || (from + fit - fit / 4..from + fit).rev();
    let plain = lower().find(|&y| {
        row(y).is_some_and(|row| {
            row.as_chunks::<4>()
                .0
                .windows(2)
                .all(|two| two[0] == two[1])
        })
    });
    let repeated = || {
        lower().find(|&y| {
            y >= GAP && row(y).is_some() && (1..GAP).all(|above| row(y) == row(y - above))
        })
    };
    let end = plain.or_else(repeated);
    end.map_or(fit, |y| (y - from).max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// White, with black dots in the rows that `ink` picks.
    fn picture(width: u32, height: u32, ink: impl Fn(u32) -> bool) -> Bitmap {
        let mut rgba = vec![255; (width * height * 4) as usize];
        for y in (0..height).filter(|&y| ink(y)) {
            let dot = ((y * width + y % width) * 4) as usize;
            rgba[dot] = 0;
        }
        Bitmap {
            width,
            height,
            rgba,
        }
    }

    fn rows(sheets: &[Vec<Slice>]) -> Vec<Vec<(usize, u32, u32)>> {
        let sheet = |one: &Vec<Slice>| {
            one.iter()
                .map(|part| (part.picture, part.from, part.rows))
                .collect()
        };
        sheets.iter().map(sheet).collect()
    }

    #[test]
    fn short_pictures_share_a_sheet() {
        let head = picture(10, 20, |_| false);
        let body = picture(5, 10, |_| false);
        let all = sheets(&[head, body], 100, 500);
        assert_eq!(rows(&all), [vec![(0, 0, 20), (1, 0, 10)]]);
        // Both are as wide as the sheet.
        assert_eq!(
            (all[0][0].height, all[0][1].top, all[0][1].height),
            (200, 200, 200)
        );
    }

    #[test]
    fn a_sheet_ends_between_two_lines() {
        // Lines of 8 rows with 2 rows between them.
        let body = picture(10, 150, |y| y % 10 < 8);
        let all = sheets(&[body], 10, 100);
        assert_eq!(rows(&all), [vec![(0, 0, 99)], vec![(0, 99, 51)]]);
    }

    #[test]
    fn without_a_gap_the_sheet_is_full() {
        let body = picture(10, 150, |_| true);
        let all = sheets(&[body], 10, 100);
        assert_eq!(rows(&all), [vec![(0, 0, 100)], vec![(0, 100, 50)]]);
    }

    #[test]
    fn odd_pictures_give_no_endless_work() {
        let flat = picture(1, 10, |_| false);
        assert!(sheets(std::slice::from_ref(&flat), 1000, 10).is_empty());
        let long = picture(1, 100_000, |_| true);
        assert_eq!(sheets(&[long], 1, 10).len(), MOST_SHEETS);
        let empty = picture(0, 0, |_| false);
        assert!(sheets(&[empty], 10, 10).is_empty());
        // Fewer bytes than its size says.
        let cut_off = Bitmap {
            width: 10,
            height: 100,
            rgba: vec![0; 4],
        };
        assert_eq!(sheets(&[cut_off], 10, 50).len(), 2);
    }
}
