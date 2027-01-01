//! Which messages an action applies to.

use std::collections::{HashMap, HashSet};

use barre_core::protocol::{Command, Flag, MessageId, Row, View};

use super::Model;

impl Model {
    /// Opens a line of the list and marks it, so that the list and the reader
    /// never point to different ones. A conversation opens at its first unread
    /// message. A message that is not a line of its own opens as itself.
    pub fn open(&mut self, id: MessageId) {
        let row = self.line_of(id);
        let line = row.map(|row| row.id);
        let opens = row.filter(|row| row.id == id).map_or(id, |row| row.opens);
        let found = self.found.iter().flat_map(|(_, rows)| rows);
        let mut known = self.rows.iter().chain(found);
        let known = known.find(|row| row.id == opens).cloned();
        match line {
            Some(line) => self.selection.click(line),
            None => self.selection = Default::default(),
        }
        if self.open != Some(opens) {
            self.close();
            self.open = Some(opens);
            self.open_row = known;
            self.send(Command::Open(opens));
        } else {
            // A second click on one that did not open.
            self.open_again();
        }
    }

    /// Asks once more for a message that could not be opened.
    pub fn open_again(&mut self) {
        if let (Some(_), Some(id)) = (self.not_opened.take(), self.open) {
            self.send(Command::Open(id));
        }
    }

    /// Opens another message of the conversation on screen.
    pub fn turn_to(&mut self, id: MessageId) {
        let conversation = self.conversation.clone();
        let Some(row) = conversation.iter().find(|row| row.id == id) else {
            return;
        };
        if self.open == Some(id) {
            return;
        }
        self.close();
        self.open = Some(id);
        self.open_row = Some(row.clone());
        self.conversation = conversation;
        self.send(Command::Open(id));
    }

    /// The line of the list that stands for a message.
    fn line_of(&self, id: MessageId) -> Option<&Row> {
        let mut rows = self.rows.iter();
        rows.find(|row| row.id == id || row.others.contains(&id))
    }

    /// The line that the actions on the open message go by.
    pub fn open_line(&self) -> Option<&Row> {
        let open = self.open?;
        self.line_of(open).or_else(|| self.row(open))
    }

    /// With the older messages of the conversations that the lines stand for.
    pub fn whole(&self, lines: &[MessageId]) -> Vec<MessageId> {
        if lines.is_empty() {
            return Vec::new();
        }
        if let [id] = lines {
            let line = self.rows.iter().find(|row| row.id == *id);
            return std::iter::once(*id)
                .chain(line.into_iter().flat_map(|row| row.others.iter().copied()))
                .collect();
        }
        let by_id: HashMap<_, _> = self.rows.iter().map(|row| (row.id, &row.others)).collect();
        let mut all = Vec::with_capacity(lines.len());
        for id in lines {
            all.push(*id);
            if let Some(others) = by_id.get(id) {
                all.extend(others.iter().copied());
            }
        }
        all
    }

    /// One message of each line: the open one, or else the newest.
    pub(crate) fn single(&self, lines: &[MessageId]) -> Vec<MessageId> {
        if lines.is_empty() {
            return Vec::new();
        }
        let Some(open) = self.open else {
            return lines.to_vec();
        };
        // Separate rows are separate targets, even when they share a thread.
        if lines.len() > 1 && (!self.settings.conversations || matches!(self.view, View::Search(_)))
        {
            return lines.to_vec();
        }
        let parent = self.line_of(open).map(|row| row.id);
        // A message in another folder can have no line in this view.
        let visible: HashSet<_> = if parent.is_none() {
            self.conversation.iter().map(|row| row.id).collect()
        } else {
            HashSet::new()
        };
        let open_in_thread = visible.contains(&open);
        lines
            .iter()
            .map(|id| {
                if Some(*id) == parent || (open_in_thread && visible.contains(id)) {
                    open
                } else {
                    *id
                }
            })
            .collect()
    }

    /// Marks one more row, or with `range` all up to it. Closes the open
    /// message if it is not among them.
    pub fn mark(&mut self, id: MessageId, range: bool) {
        match range {
            true => self.selection.shift_click(id, &self.rows),
            false => self.selection.ctrl_click(id),
        }
        self.close_unmarked();
    }

    pub fn mark_all(&mut self) {
        self.selection.all(&self.rows);
        self.close_unmarked();
    }

    /// What is on screen must be among what the next key acts on.
    fn close_unmarked(&mut self) {
        let line = self.open.and_then(|open| self.line_of(open));
        if self.open.is_some() && !line.is_some_and(|line| self.selection.contains(line.id)) {
            self.close();
        }
    }

    /// What keys, toolbar and command search act on: the marked rows. Without
    /// any, the open message, which may not be in the list.
    pub fn targets(&self) -> Vec<MessageId> {
        let marked = self.selection.ids(&self.rows);
        if marked.is_empty() {
            // A mail from a file is in no mailbox.
            self.open
                .filter(|open| !open.is_file())
                .into_iter()
                .collect()
        } else {
            marked
        }
    }

    /// Runs `command` on the targets, which leave the list, and opens the
    /// message after them.
    pub fn move_targets(&mut self, command: impl FnOnce(Vec<MessageId>) -> Command) {
        let ids = self.whole(&self.targets());
        self.leave_with(ids, command);
    }

    /// Only one message of a conversation is spam. Anyone can write a mail that
    /// joins one, and it must not take the others with it.
    pub fn spam_targets(&mut self) {
        if self.in_spam() {
            return self.not_spam();
        }
        let ids = self.single(&self.targets());
        self.leave_with(ids, Command::Spam);
    }

    pub(crate) fn leave_with(
        &mut self,
        ids: Vec<MessageId>,
        command: impl FnOnce(Vec<MessageId>) -> Command,
    ) {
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

    /// Mutes the conversations of the targets, or turns them on again.
    pub fn mute(&mut self, on: bool) {
        let ids = self.targets();
        if ids.is_empty() {
            return;
        }
        if let Some(row) = self.open_row.as_mut().filter(|row| ids.contains(&row.id)) {
            row.muted = on;
        }
        self.send(Command::Mute { ids, on });
    }

    /// Sets a flag on all targets, or removes it if all have it. A conversation
    /// has a flag as soon as one message has it, so it goes from all of them,
    /// and only one message gets it: the open one, or else the newest.
    pub fn toggle(&mut self, flag: Flag, has: fn(&Row) -> bool) {
        let ids = self.targets();
        if ids.is_empty() {
            return;
        }
        let on = if let [id] = ids.as_slice() {
            let row = self.rows.iter().find(|row| row.id == *id);
            !row.or_else(|| self.row(*id)).is_some_and(has)
        } else {
            // Multiple targets come from the selection, hence all are visible rows.
            self.rows
                .iter()
                .any(|row| self.selection.contains(row.id) && !has(row))
        };
        self.set_targets(flag, on);
    }

    pub fn set_targets(&mut self, flag: Flag, on: bool) {
        let ids = self.targets();
        // Unread is the one that is there when the flag is not.
        let gone = on == (flag == Flag::Seen);
        let ids = match gone {
            true => self.whole(&ids),
            false => self.single(&ids),
        };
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
        if ids.iter().all(|id| id.is_file()) {
            return;
        }
        self.send(Command::Set { ids, flag, on });
    }

    /// A message on its own if that is known, or else its line in the list.
    pub fn row(&self, id: MessageId) -> Option<&Row> {
        let mut all = self.conversation.iter().chain(self.rows.iter());
        let known = all.find(|row| row.id == id);
        known.or(self.open_row.as_ref().filter(|row| row.id == id))
    }
}
