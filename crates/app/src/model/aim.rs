//! Which messages an action applies to.

use barre_core::protocol::{Command, Flag, MessageId, Row};

use super::Model;

impl Model {
    /// Opens a message and marks it, so that the list and the reader never
    /// point to different ones.
    pub fn open(&mut self, id: MessageId) {
        let row = self.rows.iter().find(|row| row.id == id);
        if row.is_some() {
            self.selection.click(id);
        } else {
            self.selection = Default::default();
        }
        if self.open != Some(id) {
            let found = self.found.iter().flat_map(|(_, rows)| rows);
            let row = row.or(found.into_iter().find(|row| row.id == id)).cloned();
            self.close();
            self.open = Some(id);
            self.open_row = row;
            self.send(Command::Open(id));
        }
    }

    /// Marks one more row, or with `range` all up to it. Closes the open
    /// message if it is not among them.
    pub fn mark(&mut self, id: MessageId, range: bool) {
        match range {
            true => self.selection.shift_click(id, &self.rows),
            false => self.selection.ctrl_click(id),
        }
        if self.open.is_some_and(|open| !self.selection.contains(open)) {
            self.close();
        }
    }

    /// What keys, toolbar and command search act on: the marked rows. Without
    /// any, the open message, which may not be in the list.
    pub fn targets(&self) -> Vec<MessageId> {
        let marked = self.selection.ids(&self.rows);
        if marked.is_empty() {
            self.open.into_iter().collect()
        } else {
            marked
        }
    }

    /// Runs `command` on the targets, which leave the list, and opens the
    /// message after them.
    pub fn move_targets(&mut self, command: impl FnOnce(Vec<MessageId>) -> Command) {
        let ids = self.targets();
        if ids.is_empty() {
            return;
        }
        let was_open = self.open.is_some();
        let next = self.selection.leave(&self.rows);
        self.close();
        self.send(command(ids));
        if let Some(next) = next.filter(|_| was_open) {
            self.open(next);
        }
    }

    /// Sets a flag on all targets, or removes it if all have it.
    pub fn toggle(&mut self, flag: Flag, has: fn(&Row) -> bool) {
        let ids = self.targets();
        if ids.is_empty() {
            return;
        }
        let on = !ids.iter().all(|id| self.row(*id).is_some_and(has));
        self.set(ids, flag, on);
    }

    pub fn set(&mut self, ids: Vec<MessageId>, flag: Flag, on: bool) {
        // Nobody reports changes of a message that is not in the list.
        if let Some(row) = self.open_row.as_mut().filter(|row| ids.contains(&row.id)) {
            match flag {
                Flag::Seen => row.unread = !on,
                Flag::Flagged => row.flagged = on,
                Flag::Answered => {}
            }
        }
        self.send(Command::Set { ids, flag, on });
    }

    /// The list line of a message in the list, or of the open one.
    pub fn row(&self, id: MessageId) -> Option<&Row> {
        let listed = self.rows.iter().find(|row| row.id == id);
        listed.or(self.open_row.as_ref().filter(|row| row.id == id))
    }
}
