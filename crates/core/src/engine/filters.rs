//! Runs the filters of the user on mail that just arrived.

use super::connect::Connect;
use super::run::Core;
use crate::protocol::{Destination, Filter, Flag, MessageId, Role};
use crate::store::{Arrived, Store, StoreError, Target};

impl<C: Connect> Core<C> {
    pub async fn filter(&mut self, new: &[MessageId]) {
        if self.settings.filters.is_empty() || new.is_empty() {
            return;
        }
        let filters = self.settings.filters.clone();
        let new = new.to_vec();
        let done = self.views.run(move |views| {
            let mut store = views.store();
            let mut changed = false;
            for mail in store.arrived(&new)? {
                changed |= apply(&mut store, &filters, &mail)?;
            }
            Ok(changed)
        });
        match done.await {
            Ok(false) => {}
            Ok(true) => {
                self.push();
                self.refresh_soon();
            }
            Err(error) => self.fail(&error),
        }
    }
}

/// Every filter that matches marks. Of those that move, the first one wins.
fn apply(store: &mut Store, filters: &[Filter], mail: &Arrived) -> Result<bool, StoreError> {
    let matching: Vec<_> = filters
        .iter()
        .filter(|one| mail.date >= one.since)
        .filter(|one| one.matches(&mail.from, &mail.to, &mail.subject))
        .collect();
    let read = matching.iter().any(|one| one.mark_read);
    if read {
        store.flag(&[mail.id], Flag::Seen, true)?;
    }
    let flag = matching.iter().any(|one| one.flag);
    if flag {
        store.flag(&[mail.id], Flag::Flagged, true)?;
    }
    let target = matching.iter().find_map(|one| match one.move_to {
        Destination::Stay => None,
        Destination::Archive => Some(Target::Role(Role::Archive)),
        Destination::Trash => Some(Target::Role(Role::Trash)),
        Destination::Folder(id) => Some(Target::Folder(id)),
    });
    // An account without that folder keeps the mail in its inbox.
    let moved = match target {
        Some(target) => !store.shift(&[mail.id], None, target)?.moved.is_empty(),
        None => false,
    };
    Ok(read || flag || moved)
}
