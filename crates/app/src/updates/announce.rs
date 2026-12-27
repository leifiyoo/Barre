//! For a copy that cannot install anything by itself: a beta, one without a key
//! and one that came in no package. It hears of a newer version and the user gets
//! it from the page of the release.

use barre_core::update::{self, Tag, Web};
use barre_i18n::{key, t};

use super::{Newer, Updater};

pub struct Announce {
    pub ours: Tag,
}

impl Updater for Announce {
    fn check(&self) -> Result<Option<Newer>, String> {
        let found = update::newest(&Web::new(), self.ours);
        let found = found.map_err(|error| error.to_string())?;
        Ok(found.map(Newer::ByHand))
    }

    fn download(&self) -> Result<(), String> {
        Err(t(BY_HAND).into())
    }

    fn restart(&self) -> Result<(), String> {
        Err(t(BY_HAND).into())
    }

    fn when_quitting(&self) {}
}

const BY_HAND: &str = key("This copy of Barre is updated by hand.");
