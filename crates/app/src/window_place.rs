//! Where the window was last, so that Barre opens there again.
//!
//! It is read before there is a window and before the engine is there, so it
//! has a file of its own and is not one of the settings.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;

use gpui::{Bounds, Pixels, Size, WindowBounds, point, px, size};

/// The smallest window there is.
pub const SMALLEST: f32 = 480.0;
/// How much of the free screen a window gets that was never anywhere, and within which
/// limits: enough for a list beside a mail, and never so much that it seems to fill the screen.
const FIRST: (f32, f32) = (0.66, 0.74);
const LEAST: (f32, f32) = (900.0, 600.0);
const MOST: (f32, f32) = (1200.0, 780.0);
/// A window may reach this far over the edge. Windows counts an invisible frame.
const FRAME: f32 = 10.0;
/// Stands before the numbers. Older files have none: their sizes were too large on macOS.
const VERSION: &str = "2";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    /// Where it lies when it is not maximized.
    pub bounds: Bounds<Pixels>,
    pub maximized: bool,
}

/// A screen, and the part of it that the taskbar leaves free.
#[derive(Debug, Clone, Copy)]
pub struct Screen {
    pub all: Bounds<Pixels>,
    pub free: Bounds<Pixels>,
}

impl Place {
    pub fn of(window: WindowBounds) -> Self {
        Self {
            bounds: window.get_bounds(),
            maximized: matches!(window, WindowBounds::Maximized(_)),
        }
    }

    fn parse(text: &str) -> Option<Self> {
        let mut words = text.split_whitespace();
        if words.next()? != VERSION {
            return None;
        }
        let mut number = || {
            let number: f32 = words.next()?.parse().ok()?;
            (number.abs() <= 100_000.0).then_some(number)
        };
        let (x, y) = (number()?, number()?);
        let (width, height) = (number()?, number()?);
        let maximized = number()? != 0.0;
        (width > 0.0 && height > 0.0).then(|| Self {
            bounds: Bounds {
                origin: point(px(x), px(y)),
                size: size(px(width), px(height)),
            },
            maximized,
        })
    }

    fn text(&self) -> String {
        let Bounds { origin, size } = self.bounds;
        format!(
            "{VERSION} {} {} {} {} {}\n",
            f32::from(origin.x),
            f32::from(origin.y),
            f32::from(size.width),
            f32::from(size.height),
            u8::from(self.maximized),
        )
    }
}

/// `None` if there is none or it says something else.
pub fn read(file: &Path) -> Option<Place> {
    let mut text = String::new();
    File::open(file)
        .ok()?
        .take(200)
        .read_to_string(&mut text)
        .ok()?;
    Place::parse(&text)
}

pub fn write(file: &Path, place: Place) -> io::Result<()> {
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(file, place.text())
}

/// How the window opens, and on which of the `screens`. `None` for the screen
/// means the first one. A window whose screen is gone comes to the middle of the
/// first one. All of a window is on what its screen has free.
pub fn opening(saved: Option<Place>, screens: &[Screen]) -> (WindowBounds, Option<usize>) {
    let found = saved.and_then(|place| {
        let middle = place.bounds.center();
        let at = screens.iter().position(|one| one.all.contains(&middle))?;
        Some((place.bounds.origin, at))
    });
    let free = screens
        .get(found.map_or(0, |(_, at)| at))
        .map(|one| one.free);
    let wanted = saved.map_or_else(
        || first(free.map_or(size(px(MOST.0), px(MOST.1)), |free| free.size)),
        |place| place.bounds.size,
    );
    let size = free.map_or(wanted, |free| fit(wanted, free.size));
    let bounds = match (found, free) {
        (Some((origin, _)), Some(free)) => Bounds {
            origin: point(
                within(origin.x, size.width, free.left(), free.right()),
                within(origin.y, size.height, free.top(), free.bottom()),
            ),
            size,
        },
        (_, Some(free)) => Bounds::centered_at(free.center(), size),
        (_, None) => Bounds {
            origin: point(px(0.0), px(0.0)),
            size,
        },
    };
    let window = match saved.is_some_and(|place| place.maximized) {
        true => WindowBounds::Maximized(bounds),
        false => WindowBounds::Windowed(bounds),
    };
    (window, found.map(|(_, at)| at))
}

fn first(free: Size<Pixels>) -> Size<Pixels> {
    size(
        (free.width * FIRST.0).clamp(px(LEAST.0), px(MOST.0)),
        (free.height * FIRST.1).clamp(px(LEAST.1), px(MOST.1)),
    )
}

/// Moves what is too far out back to the edge.
fn within(at: Pixels, length: Pixels, from: Pixels, to: Pixels) -> Pixels {
    let (low, high) = (from - px(FRAME), to - length + px(FRAME));
    match at {
        at if at < low => from,
        at if at > high => (to - length).max(from),
        at => at,
    }
}

fn fit(wanted: Size<Pixels>, room: Size<Pixels>) -> Size<Pixels> {
    let one = |wanted: Pixels, room: Pixels| wanted.min(room).max(px(SMALLEST));
    size(
        one(wanted.width, room.width),
        one(wanted.height, room.height),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
        Bounds {
            origin: point(px(x), px(y)),
            size: size(px(width), px(height)),
        }
    }

    fn screens() -> [Screen; 2] {
        [0.0, 1920.0].map(|x| Screen {
            all: area(x, 0.0, 1920.0, 1080.0),
            free: area(x, 0.0, 1920.0, 1040.0),
        })
    }

    fn saved(x: f32, y: f32, width: f32, height: f32) -> Option<Place> {
        Some(Place {
            bounds: area(x, y, width, height),
            maximized: false,
        })
    }

    #[test]
    fn a_window_comes_back_where_it_was_also_maximized() {
        let mut place = saved(2000.0, 100.0, 900.0, 700.0).unwrap();
        let (window, screen) = opening(Some(place), &screens());
        assert_eq!(window, WindowBounds::Windowed(place.bounds));
        assert_eq!(screen, Some(1));
        place.maximized = true;
        let (window, screen) = opening(Some(place), &screens());
        assert_eq!(window, WindowBounds::Maximized(place.bounds));
        assert_eq!(screen, Some(1));
    }

    #[test]
    fn a_window_of_a_missing_screen_comes_to_the_first() {
        let (window, screen) = opening(saved(5000.0, 100.0, 900.0, 700.0), &screens());
        assert_eq!(screen, None);
        assert_eq!(window.get_bounds(), area(510.0, 170.0, 900.0, 700.0));
    }

    #[test]
    fn a_window_stays_on_its_screen() {
        let (window, _) = opening(saved(-10.0, -30.0, 3000.0, 1100.0), &screens()[..1]);
        assert_eq!(window.get_bounds().size, size(px(1920.0), px(1040.0)));
        assert_eq!(window.get_bounds().origin.y, px(0.0));
        let (window, _) = opening(None, &screens());
        let bounds = window.get_bounds();
        assert_eq!(bounds.size.width, px(1200.0));
        assert_eq!(bounds.center(), screens()[0].free.center());
        // The bottom would lie outside.
        let (window, _) = opening(saved(400.0, 300.0, 1000.0, 900.0), &screens());
        assert_eq!(window.get_bounds(), area(400.0, 140.0, 1000.0, 900.0));
    }

    #[test]
    fn the_first_window_leaves_room_around_it() {
        // MacBooks without menu bar, title bar and Dock, and one without much room.
        for (across, down) in [(1280.0, 690.0), (1408.0, 740.0), (1728.0, 980.0)] {
            let free = area(0.0, 24.0, across, down);
            let screen = Screen { all: free, free };
            let window = opening(None, &[screen]).0.get_bounds();
            assert!(window.size.width <= px(across * 0.72), "{across}");
            assert!(window.size.height <= px(down * 0.88), "{across}");
        }
        let free = area(0.0, 0.0, 800.0, 560.0);
        let screen = Screen { all: free, free };
        assert_eq!(opening(None, &[screen]).0.get_bounds(), free);
    }

    #[test]
    fn what_is_written_is_read_and_nonsense_is_not() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("Barre/window");
        assert_eq!(read(&file), None);
        let place = Place {
            bounds: area(-8.5, 0.0, 900.0, 700.0),
            maximized: true,
        };
        write(&file, place).unwrap();
        assert_eq!(read(&file), Some(place));
        for text in [
            "",
            "1 2 3",
            // From an older Barre.
            "10 10 1280 800 0",
            "2 a b c d e",
            "2 0 0 NaN 5 0",
            "2 0 0 -4 5 0",
            "2 inf 0 4 5 0",
        ] {
            fs::write(&file, text).unwrap();
            assert_eq!(read(&file), None, "{text}");
        }
    }
}
