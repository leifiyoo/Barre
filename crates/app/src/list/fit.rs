//! What the line above the list keeps when the list is narrow, so that nothing lies
//! over the name of the view.

/// Of the name, in points of text.
pub const TITLE: f32 = 20.0;
const SMALL_TITLE: f32 = 17.0;
/// A longer name is cut off, so it asks for no more room than this.
const LONGEST: f32 = 200.0;
/// The pill around the name, with its arrow.
const PILL: f32 = 52.0;
/// With a small name it has less room at its ends.
const SMALL_PILL: f32 = 44.0;
/// The room at both ends and in the middle of the line.
const EDGES: f32 = 24.0;
/// Between two buttons.
const BETWEEN: f32 = 6.0;
/// A button with an icon alone.
const ICON: f32 = 40.0;

/// What is there to show.
#[derive(Clone, Copy, Default)]
pub struct Wanted {
    pub title_chars: usize,
    pub offline: bool,
    pub empty: bool,
    pub unread: bool,
    pub unread_on: bool,
}

/// What gives way, in this order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Head {
    pub write_icon: bool,
    pub empty_icon: bool,
    pub unread_icon: bool,
    pub offline_icon: bool,
    /// The key and the command search still speak a mail.
    pub no_speak: bool,
    /// New mail still arrives by itself, and the key still asks for it.
    pub no_refresh: bool,
    pub small_title: bool,
}

impl Head {
    /// The first that fits into `width`, or else the one that gave way the most.
    pub fn fit(width: f32, wanted: Wanted) -> Self {
        let mut head = Self::default();
        let steps: [fn(&mut Self); 7] = [
            |head| head.write_icon = true,
            |head| head.empty_icon = true,
            |head| head.unread_icon = true,
            |head| head.offline_icon = true,
            |head| head.no_speak = true,
            |head| head.no_refresh = true,
            |head| head.small_title = true,
        ];
        for step in steps {
            if head.fits(width, wanted) {
                break;
            }
            step(&mut head);
        }
        head
    }

    pub fn title_size(self) -> f32 {
        match self.small_title {
            true => SMALL_TITLE,
            false => TITLE,
        }
    }

    /// How wide the name and its pill are, roughly. Letters are about half as wide
    /// as they are high.
    pub fn title_width(self, chars: usize) -> f32 {
        let pill = if self.small_title { SMALL_PILL } else { PILL };
        (chars as f32 * self.title_size() * 0.5 + pill).min(LONGEST)
    }

    pub fn fits(self, width: f32, wanted: Wanted) -> bool {
        self.needs(wanted) <= width
    }

    fn needs(self, wanted: Wanted) -> f32 {
        let pick = |icon: bool, word: f32| if icon { ICON } else { word };
        let offline = match self.offline_icon {
            true => 24.0,
            false => 80.0,
        };
        let unread = match wanted.unread_on {
            true => pick(self.unread_icon, 96.0),
            false => ICON,
        };
        let buttons = [
            wanted.offline.then_some(offline),
            wanted.empty.then(|| pick(self.empty_icon, 112.0)),
            wanted.unread.then_some(unread),
            (!self.no_refresh).then_some(ICON),
            (!self.no_speak).then_some(ICON),
            Some(pick(self.write_icon, 108.0)),
        ];
        let buttons: f32 = buttons.iter().flatten().map(|width| width + BETWEEN).sum();
        EDGES + self.title_width(wanted.title_chars) + buttons - BETWEEN
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inboxes() -> Wanted {
        Wanted {
            title_chars: "All inboxes".len(),
            unread: true,
            unread_on: true,
            ..Wanted::default()
        }
    }

    #[test]
    fn a_wide_list_shows_everything() {
        assert_eq!(Head::fit(900.0, inboxes()), Head::default());
    }

    #[test]
    fn everything_fits_the_narrowest_list() {
        let long = Wanted {
            title_chars: 60,
            ..inboxes()
        };
        let trash = Wanted {
            title_chars: "Trash".len(),
            empty: true,
            offline: true,
            ..inboxes()
        };
        let offline = Wanted {
            offline: true,
            ..inboxes()
        };
        for wanted in [inboxes(), trash, offline] {
            let head = Head::fit(280.0, wanted);
            assert!(head.fits(280.0, wanted), "{head:?}");
        }
        // A long name is cut off, and the buttons make all the room they can.
        assert!(Head::fit(280.0, long).no_refresh);
    }
}
