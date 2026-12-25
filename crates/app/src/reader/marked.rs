//! What is marked on a drawn page: from one letter to another, in the order in which
//! the mail is read.

use std::cmp::Ordering;
use std::ops::Range;

use barre_core::mime::{PageLetter, PageLine, Place, is_bidi_control, is_invisible};

/// Before the letter with this number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Spot {
    line: usize,
    letter: usize,
}

impl Spot {
    pub fn new(line: usize, letter: usize) -> Self {
        Self { line, letter }
    }

    /// The line, if this is before its first letter.
    pub fn opens_line(self) -> Option<usize> {
        (self.letter == 0).then_some(self.line)
    }

    /// Behind this letter.
    pub fn after(self) -> Self {
        Self::new(self.line, self.letter + 1)
    }
}

pub type Marked = Range<Spot>;

fn spot(line: usize, letter: usize) -> Spot {
    Spot { line, letter }
}

/// How far a value is from a stretch.
fn away(value: f32, from: f32, to: f32) -> f32 {
    (from - value).max(value - to).max(0.0)
}

pub fn extent(line: &PageLine) -> Place {
    let left = line.letters.iter().map(|letter| letter.left);
    let right = line.letters.iter().map(|letter| letter.right);
    let x = left.fold(f32::MAX, f32::min);
    Place {
        x,
        y: line.top,
        width: right.fold(f32::MIN, f32::max) - x,
        height: line.height,
    }
}

/// The line at a point, or the closest one, and the number of the letter there.
fn letter_at(lines: &[PageLine], x: f32, y: f32) -> Option<(usize, usize)> {
    let distance = |line: &PageLine| {
        let place = extent(line);
        let below = away(y, place.y, place.y + place.height);
        (below, away(x, place.x, place.x + place.width))
    };
    let closer = |one: &(f32, f32), other: &(f32, f32)| {
        let height = one.0.total_cmp(&other.0);
        height.then(one.1.total_cmp(&other.1))
    };
    let far = lines.iter().map(distance).enumerate();
    let (number, _) = far.min_by(|one, other| closer(&one.1, &other.1))?;
    let letters = lines.get(number)?.letters.iter().enumerate();
    let letter = letters.min_by(|(_, one), (_, other)| {
        away(x, one.left, one.right).total_cmp(&away(x, other.left, other.right))
    });
    Some((number, letter?.0))
}

/// The place between two letters that is closest to a point.
pub fn closest(lines: &[PageLine], x: f32, y: f32) -> Option<Spot> {
    let (number, place) = letter_at(lines, x, y)?;
    let letters = &lines.get(number)?.letters;
    let letter = letters.get(place)?;
    let is_right_half = x > f32::midpoint(letter.left, letter.right);
    // Hebrew and Arabic go on to the left.
    let is_after = is_right_half != runs_left(letters, place);
    Some(spot(number, place + usize::from(is_after)))
}

fn runs_left(letters: &[PageLetter], place: usize) -> bool {
    let beside = letters.get(place + 1).map(|next| (place, next));
    let beside = beside.or_else(|| Some((place.checked_sub(1)?, letters.get(place)?)));
    beside
        .and_then(|(one, next)| Some(next.left < letters.get(one)?.left))
        .unwrap_or(false)
}

/// From the start to the end of the text.
pub fn all(lines: &[PageLine]) -> Option<Marked> {
    let last = lines.last()?;
    Some(spot(0, 0)..spot(lines.len() - 1, last.letters.len()))
}

/// The word at a point.
pub fn word(lines: &[PageLine], x: f32, y: f32) -> Option<Marked> {
    let (number, place) = letter_at(lines, x, y)?;
    let line = lines.get(number)?;
    let kinds: Vec<_> = pieces(line).map(|(text, _)| kind(text)).collect();
    let here = *kinds.get(place)?;
    let same = |kind: &&u8| **kind == here;
    let before = kinds.get(..place)?.iter().rev().take_while(same).count();
    let after = kinds.get(place..)?.iter().take_while(same).count();
    Some(spot(number, place - before)..spot(number, place + after))
}

/// Words, spaces and signs.
fn kind(text: &str) -> u8 {
    match text.chars().next() {
        Some(letter) if letter.is_alphanumeric() || letter == '_' => 0,
        Some(letter) if letter.is_whitespace() => 1,
        _ => 2,
    }
}

/// The paragraph at a point, over all its lines.
pub fn paragraph(lines: &[PageLine], x: f32, y: f32) -> Option<Marked> {
    let (number, _) = letter_at(lines, x, y)?;
    let goes_on = |line: &&PageLine| line.goes_on;
    let before = lines.get(..number)?.iter().rev().take_while(goes_on);
    let after = lines.get(number..)?.iter().take_while(goes_on);
    let (first, last) = (number - before.count(), number + after.count());
    let last = last.min(lines.len() - 1);
    Some(spot(first, 0)..spot(last, lines.get(last)?.letters.len()))
}

/// The letters of a line with their text.
pub fn pieces(line: &PageLine) -> impl Iterator<Item = (&str, &PageLetter)> {
    let mut rest = line.text.as_str();
    line.letters.iter().map(move |letter| {
        let cut = rest.split_at_checked(usize::from(letter.bytes));
        let (text, after) = cut.unwrap_or((rest, ""));
        rest = after;
        (text, letter)
    })
}

/// The marked lines with the numbers of their marked letters.
fn parts<'a>(
    lines: &'a [PageLine],
    marked: &Marked,
) -> impl Iterator<Item = (&'a PageLine, Range<usize>)> + use<'a> {
    let Marked { start, end } = marked.clone();
    let count = (end.line + 1).saturating_sub(start.line);
    let lines = lines.iter().enumerate().skip(start.line).take(count);
    lines.map(move |(number, line)| {
        let from = match number.cmp(&start.line) {
            Ordering::Equal => start.letter,
            _ => 0,
        };
        let to = match number.cmp(&end.line) {
            Ordering::Equal => end.letter,
            _ => line.letters.len(),
        };
        (line, from..to.max(from))
    })
}

/// Where the marked letters stand. Letters side by side are one place.
pub fn places(lines: &[PageLine], marked: &Marked) -> Vec<Place> {
    let mut places: Vec<Place> = Vec::new();
    for (line, part) in parts(lines, marked) {
        let first = places.len();
        for letter in line.letters.get(part).unwrap_or_default() {
            let last = places.get_mut(first..).and_then(<[_]>::last_mut);
            match last {
                Some(last)
                    if away(letter.left, last.x, last.x + last.width) < 1.0
                        || away(letter.right, last.x, last.x + last.width) < 1.0 =>
                {
                    let right = letter.right.max(last.x + last.width);
                    last.x = last.x.min(letter.left);
                    last.width = right - last.x;
                }
                _ => places.push(Place {
                    x: letter.left,
                    y: line.top,
                    width: letter.right - letter.left,
                    height: line.height,
                }),
            }
        }
    }
    places
}

/// A mail must not put something on the clipboard that nobody saw. In a terminal a
/// line break would even run what stands before it.
pub fn plain(letter: char) -> Option<char> {
    match letter {
        _ if is_invisible(letter) || is_bidi_control(letter) => None,
        // Without a shape of their own. Whole sentences can be written in the last ones.
        '\u{115F}'
        | '\u{1160}'
        | '\u{17B4}'
        | '\u{17B5}'
        | '\u{180B}'..='\u{180F}'
        | '\u{3164}'
        | '\u{FE00}'..='\u{FE0E}'
        | '\u{FFA0}'
        | '\u{E0000}'..='\u{E0FFF}' => None,
        '\u{2028}' | '\u{2029}' => Some(' '),
        _ if letter.is_control() => Some(' '),
        _ => Some(letter),
    }
}

pub fn text(lines: &[PageLine], marked: &Marked) -> String {
    let mut all = String::new();
    let mut before: Option<&PageLine> = None;
    for (line, part) in parts(lines, marked) {
        if part.is_empty() {
            continue;
        }
        match before {
            Some(before) if before.goes_on => {
                if !all.ends_with(char::is_whitespace) && line.text.is_ascii() {
                    all.push(' ');
                }
            }
            // Cells of a table stand beside each other.
            Some(before)
                if line.top < before.top + before.height / 2.0
                    && line.top >= before.top - before.height / 2.0 =>
            {
                all.push('\t');
            }
            Some(_) => all.push('\n'),
            None => {}
        }
        before = Some(line);
        for (text, _) in pieces(line).skip(part.start).take(part.len()) {
            all.extend(text.chars().filter_map(plain));
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every letter is 10 wide.
    fn line(text: &str, left: f32, top: f32, goes_on: bool) -> PageLine {
        let letters = text.chars().enumerate().map(|(place, letter)| PageLetter {
            bytes: letter.len_utf8() as u16,
            left: left + place as f32 * 10.0,
            right: left + place as f32 * 10.0 + 10.0,
        });
        PageLine {
            text: text.into(),
            top,
            height: 20.0,
            letters: letters.collect(),
            goes_on,
        }
    }

    fn page() -> Vec<PageLine> {
        vec![
            line("Größe is ", 0.0, 0.0, true),
            line("fine.", 0.0, 20.0, false),
            line("Hours", 0.0, 60.0, false),
            line("12", 200.0, 60.0, false),
        ]
    }

    #[test]
    fn a_point_finds_the_closest_gap_between_letters() {
        let page = page();
        assert_eq!(closest(&page, 14.0, 5.0), Some(spot(0, 1)));
        assert_eq!(closest(&page, 16.0, 5.0), Some(spot(0, 2)));
        assert_eq!(closest(&page, 900.0, 30.0), Some(spot(1, 5)));
        assert_eq!(closest(&page, 180.0, 65.0), Some(spot(3, 0)));
        assert_eq!(closest(&page, -5.0, -50.0), Some(spot(0, 0)));
        assert_eq!(closest(&[], 0.0, 0.0), None);
        // From right to left the right side comes first.
        let mut hebrew = line("אבג", 0.0, 0.0, false);
        hebrew.letters.reverse();
        assert_eq!(closest(&[hebrew.clone()], 29.0, 5.0), Some(spot(0, 0)));
        assert_eq!(closest(&[hebrew], 1.0, 5.0), Some(spot(0, 3)));
    }

    #[test]
    fn a_word_and_a_paragraph_know_where_they_end() {
        let page = page();
        let word = word(&page, 25.0, 5.0).unwrap();
        assert_eq!(text(&page, &word), "Größe");
        let paragraph = paragraph(&page, 25.0, 25.0).unwrap();
        assert_eq!(text(&page, &paragraph), "Größe is fine.");
    }

    #[test]
    fn lines_paragraphs_and_cells_are_copied_apart() {
        let page = page();
        let whole = all(&page).unwrap();
        assert_eq!(text(&page, &whole), "Größe is fine.\nHours\t12");
        assert_eq!(text(&page, &(spot(1, 2)..spot(2, 1))), "ne.\nH");
        assert_eq!(text(&page, &(spot(1, 2)..spot(1, 2))), "");
    }

    #[test]
    fn nothing_invisible_is_copied() {
        let page = [line(
            "a\r\u{1b}b\u{200b}\u{202e}c\u{2028}d\u{e0041}\u{3164}",
            0.0,
            0.0,
            false,
        )];
        assert_eq!(text(&page, &all(&page).unwrap()), "a bc d");
    }

    #[test]
    fn marked_letters_side_by_side_are_one_place() {
        let places = places(&page(), &(spot(0, 1)..spot(1, 2)));
        let sizes: Vec<_> = places.iter().map(|one| (one.x, one.width)).collect();
        assert_eq!(sizes, [(10.0, 80.0), (0.0, 20.0)]);
    }
}
