//! Only the unread mail of the list.

use std::rc::Rc;

use barre_core::protocol::Row;

use super::Model;

impl Model {
    pub(super) fn rows_arrived(&mut self, rows: Vec<Row>) {
        self.every = Rc::new(rows);
        self.narrow();
        self.loaded = true;
    }

    pub fn set_unread_only(&mut self, on: bool) {
        self.unread_only = on;
        self.narrow();
    }

    /// The open mail stays: reading it must not pull it away under the eyes.
    fn narrow(&mut self) {
        self.rows = match self.unread_only {
            false => self.every.clone(),
            true => {
                let open = self.open;
                let is_open = |id| Some(id) == open;
                let kept = self.every.iter().filter(|row| {
                    row.unread || is_open(row.id) || row.others.iter().any(|id| is_open(*id))
                });
                Rc::new(kept.cloned().collect())
            }
        };
        self.selection.retain(&self.rows);
    }
}
