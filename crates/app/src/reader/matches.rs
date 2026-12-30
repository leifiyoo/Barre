//! Where a word stands in the open mail. Capital letters make no difference.

use std::ops::Range;

use barre_core::mime::PageLine;

use super::marked::{self, Marked, Spot};

/// More would not help anybody and would slow down every frame.
pub const MOST: usize = 1_000;

/// The places of `needle` in `text`, in bytes of `text`.
pub fn in_text(text: &str, needle: &str, room: usize) -> Vec<Range<usize>> {
    if room == 0 || text.is_empty() || needle.is_empty() {
        return Vec::new();
    }
    let needle: String = needle.chars().flat_map(char::to_lowercase).collect();
    if text.is_ascii() {
        return text
            .to_ascii_lowercase()
            .match_indices(&needle)
            .take(room)
            .map(|(start, found)| start..start + found.len())
            .collect();
    }
    let small: String = text.chars().flat_map(char::to_lowercase).collect();
    // Matches come in order. Walk the original letters alongside them instead of
    // storing a pair of offsets for every byte in the message.
    let mut letters = text.char_indices();
    let mut end = 0;
    let mut original = 0..0;
    let mut source = |byte: usize| {
        while byte >= end {
            let (at, letter) = letters.next()?;
            end += letter.to_lowercase().map(char::len_utf8).sum::<usize>();
            original = at..at + letter.len_utf8();
        }
        Some(original.clone())
    };
    small
        .match_indices(&needle)
        .take(room)
        .filter_map(|(start, found)| {
            Some(source(start)?.start..source(start + found.len() - 1)?.end)
        })
        .collect()
}

/// The places of `needle` on a drawn page. It finds only letters that can be seen,
/// also across the lines of a paragraph.
pub fn on_page(lines: &[PageLine], needle: &str) -> Vec<Marked> {
    if needle.is_empty() {
        return Vec::new();
    }
    let mut all = String::new();
    // The letter that each byte of `all` comes from.
    let mut spots: Vec<Spot> = Vec::new();
    let mut before: Option<&PageLine> = None;
    for (number, line) in lines.iter().enumerate() {
        if let Some(before) = before {
            let between = match before.goes_on {
                false => Some('\n'),
                true => {
                    (!all.ends_with(char::is_whitespace) && line.text.is_ascii()).then_some(' ')
                }
            };
            if let Some(between) = between {
                all.push(between);
                spots.push(Spot::new(number, 0));
            }
        }
        before = Some(line);
        for (place, (text, _)) in marked::pieces(line).enumerate() {
            all.extend(text.chars().filter_map(marked::plain));
            spots.resize(all.len(), Spot::new(number, place));
        }
    }
    in_text(&all, needle, MOST)
        .into_iter()
        .filter_map(|found| {
            let first = *spots.get(found.start)?;
            let last = *spots.get(found.end.checked_sub(1)?)?;
            Some(first..last.after())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use barre_core::mime::PageLetter;

    use super::*;

    #[test]
    fn capitals_and_umlauts_make_no_difference() {
        assert_eq!(in_text("Über über", "ÜBER", MOST), [0..5, 6..11]);
        assert_eq!(in_text("aaaa", "aa", MOST), [0..2, 2..4]);
        // Small, this capital is two letters.
        assert_eq!(in_text("İs it", "is", MOST), Vec::<Range<usize>>::new());
        assert_eq!(in_text("İs a", "s a", MOST).first(), Some(&(2..5)));
        assert_eq!(in_text("İİ", "i", MOST).len(), 2);
        assert_eq!(in_text("text", "", MOST), Vec::<Range<usize>>::new());
    }

    #[test]
    fn each_block_uses_only_the_remaining_highlights() {
        let first = in_text(&"x".repeat(MOST - 1), "x", MOST);
        let last = in_text("xx", "x", MOST - first.len());
        assert_eq!(last.as_slice(), std::slice::from_ref(&(0..1)));
        assert!(in_text("x", "x", MOST - first.len() - last.len()).is_empty());
    }

    #[test]
    fn matches_report_original_utf8_after_width_changes() {
        // The Kelvin sign becomes one byte and dotted I becomes three.
        assert_eq!(in_text("K İ é É", "é", MOST), [7..9, 10..12]);
        assert_eq!(
            in_text("K İ é É", "i\u{307}", MOST).as_slice(),
            std::slice::from_ref(&(4..6))
        );
        assert_eq!(in_text("İİ", "\u{307}", MOST), [0..2, 2..4]);
        assert!(in_text("abc", "K", MOST).is_empty());
        assert_eq!(
            in_text("aka", "K", MOST).as_slice(),
            std::slice::from_ref(&(1..2))
        );
    }

    fn line(text: &str, goes_on: bool) -> PageLine {
        let letters = text.chars().enumerate().map(|(place, letter)| PageLetter {
            bytes: letter.len_utf8() as u16,
            left: place as f32 * 10.0,
            right: place as f32 * 10.0 + 10.0,
        });
        PageLine {
            text: text.into(),
            top: 0.0,
            height: 20.0,
            letters: letters.collect(),
            goes_on,
        }
    }

    #[test]
    fn words_of_one_paragraph_are_found_across_its_lines() {
        let page = [
            line("Grüße aus ", true),
            line("Köln", false),
            line("Bonn", false),
        ];
        let found = on_page(&page, "aus köln");
        assert_eq!(found, [Spot::new(0, 6)..Spot::new(1, 4)]);
        assert_eq!(marked::text(&page, &found[0]), "aus Köln");
        // Two paragraphs are not one sentence.
        assert_eq!(on_page(&page, "köln bonn"), []);
        assert_eq!(on_page(&page, "o"), [Spot::new(2, 1)..Spot::new(2, 2)]);
    }
}
