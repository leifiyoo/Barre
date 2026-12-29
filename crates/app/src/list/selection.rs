use std::collections::{HashMap, HashSet};

use barre_core::protocol::{MessageId, Row};

/// Which rows are marked. It remembers messages, not places, so it stays right
/// when mail arrives or leaves above it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Selection {
    marked: HashSet<MessageId>,
    /// Where a range starts.
    anchor: Option<MessageId>,
    /// The row that was touched last. Next and previous start here.
    current: Option<MessageId>,
}

impl Selection {
    pub fn contains(&self, id: MessageId) -> bool {
        self.marked.contains(&id)
    }

    /// Whether the keyboard is at this row.
    pub fn is_current(&self, id: MessageId) -> bool {
        self.current == Some(id)
    }

    pub fn len(&self) -> usize {
        self.marked.len()
    }

    /// The marked messages in the order of the list.
    pub fn ids(&self, rows: &[Row]) -> Vec<MessageId> {
        rows.iter()
            .map(|row| row.id)
            .filter(|id| self.marked.contains(id))
            .collect()
    }

    pub fn click(&mut self, id: MessageId) {
        self.marked = HashSet::from([id]);
        self.anchor = Some(id);
        self.current = Some(id);
    }

    /// Adds or removes one row.
    pub fn ctrl_click(&mut self, id: MessageId) {
        if !self.marked.remove(&id) {
            self.marked.insert(id);
        }
        self.anchor = Some(id);
        self.current = Some(id);
    }

    /// Marks everything from the last plain click up to `id`.
    pub fn shift_click(&mut self, id: MessageId, rows: &[Row]) {
        let place = |wanted| rows.iter().position(|row| Some(row.id) == wanted);
        let (Some(from), Some(to)) = (place(self.anchor), place(Some(id))) else {
            return self.click(id);
        };
        self.marked = rows
            .iter()
            .take(from.max(to) + 1)
            .skip(from.min(to))
            .map(|row| row.id)
            .collect();
        self.current = Some(id);
    }

    /// The place next to the row that was touched last.
    pub fn beside(&self, down: bool, rows: &[Row]) -> usize {
        match rows.iter().position(|row| Some(row.id) == self.current) {
            Some(place) if down => (place + 1).min(rows.len().saturating_sub(1)),
            Some(place) => place.saturating_sub(1),
            None => 0,
        }
    }

    pub fn all(&mut self, rows: &[Row]) {
        self.marked = rows.iter().map(|row| row.id).collect();
    }

    /// Moves down one row and returns its place. Stops at the last row.
    pub fn next(&mut self, rows: &[Row]) -> Option<usize> {
        self.step(true, rows)
    }

    /// Moves up one row and returns its place. Stops at the first row.
    pub fn prev(&mut self, rows: &[Row]) -> Option<usize> {
        self.step(false, rows)
    }

    fn step(&mut self, down: bool, rows: &[Row]) -> Option<usize> {
        let place = self.beside(down, rows);
        self.click(rows.get(place)?.id);
        Some(place)
    }

    /// The marked rows are about to leave. Marks the one after them, or the one
    /// before if they were the last.
    pub fn leave(&mut self, rows: &[Row]) -> Option<MessageId> {
        let last = rows.iter().rposition(|row| self.contains(row.id))?;
        let stays = |row: &&Row| !self.contains(row.id);
        let next = rows
            .iter()
            .skip(last + 1)
            .find(stays)
            .or_else(|| rows.iter().take(last).rev().find(stays))
            .map(|row| row.id);
        *self = Self::default();
        if let Some(id) = next {
            self.click(id);
        }
        next
    }

    /// Forgets messages that are no longer in the list. After an answer, a
    /// conversation has another newest message, and stays marked.
    pub fn retain(&mut self, rows: &[Row]) {
        if self.marked.is_empty() && self.current.is_none() {
            return;
        }
        let touched: HashSet<_> = self
            .marked
            .iter()
            .copied()
            .chain(self.anchor)
            .chain(self.current)
            .collect();
        let mut now = HashMap::new();
        for row in rows {
            for id in row.others.iter().chain([&row.id]) {
                if touched.contains(id) {
                    now.insert(*id, row.id);
                }
            }
        }
        let place = |id: MessageId| now.get(&id).copied();
        self.marked = self.marked.iter().copied().filter_map(place).collect();
        self.anchor = self.anchor.and_then(place);
        self.current = self.current.and_then(place);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use barre_core::protocol::AccountId;

    fn rows(ids: &[i64]) -> Vec<Row> {
        ids.iter()
            .map(|id| Row {
                id: MessageId(*id),
                account: AccountId(1),
                from: String::new(),
                address: String::new(),
                subject: String::new(),
                preview: String::new(),
                date: 0,
                unread: false,
                flagged: false,
                attachments: false,
                proven: false,
                muted: false,
                count: 1,
                others: Vec::new(),
                opens: MessageId(*id),
                wakes: None,
                unanswered: false,
                draft: false,
                summarized: false,
            })
            .collect()
    }

    fn marked(selection: &Selection, rows: &[Row]) -> Vec<i64> {
        selection.ids(rows).iter().map(|id| id.0).collect()
    }

    #[test]
    fn shift_click_marks_a_range_in_both_directions() {
        let rows = rows(&[1, 2, 3, 4, 5]);
        let mut selection = Selection::default();
        selection.click(MessageId(3));
        selection.shift_click(MessageId(5), &rows);
        assert_eq!(marked(&selection, &rows), [3, 4, 5]);
        selection.shift_click(MessageId(1), &rows);
        assert_eq!(marked(&selection, &rows), [1, 2, 3]);
    }

    #[test]
    fn shift_click_without_a_start_marks_one_row() {
        let rows = rows(&[1, 2]);
        let mut selection = Selection::default();
        selection.shift_click(MessageId(2), &rows);
        assert_eq!(marked(&selection, &rows), [2]);
    }

    #[test]
    fn ctrl_click_toggles_one_row() {
        let rows = rows(&[1, 2, 3]);
        let mut selection = Selection::default();
        selection.click(MessageId(1));
        selection.ctrl_click(MessageId(3));
        assert_eq!(marked(&selection, &rows), [1, 3]);
        selection.ctrl_click(MessageId(1));
        assert_eq!(marked(&selection, &rows), [3]);
    }

    #[test]
    fn next_and_prev_stop_at_the_ends() {
        let rows = rows(&[1, 2]);
        let mut selection = Selection::default();
        assert_eq!(selection.next(&rows), Some(0));
        assert_eq!(selection.next(&rows), Some(1));
        assert_eq!(selection.next(&rows), Some(1));
        assert_eq!(selection.prev(&rows), Some(0));
        assert_eq!(selection.prev(&rows), Some(0));
        assert_eq!(selection.next(&[]), None);
    }

    #[test]
    fn the_next_row_is_marked_after_the_current_one_is_archived() {
        let rows = rows(&[1, 2, 3, 4]);
        let mut selection = Selection::default();
        selection.click(MessageId(2));
        selection.shift_click(MessageId(3), &rows);
        assert_eq!(selection.leave(&rows), Some(MessageId(4)));
        assert_eq!(marked(&selection, &rows), [4]);
        // It was the last one, so the row above takes over.
        assert_eq!(selection.leave(&rows), Some(MessageId(3)));
        selection.shift_click(MessageId(1), &rows);
        selection.ctrl_click(MessageId(4));
        assert_eq!(selection.leave(&rows), None);
        assert_eq!(selection.len(), 0);
    }

    #[test]
    fn a_conversation_stays_marked_after_an_answer() {
        let mut selection = Selection::default();
        selection.click(MessageId(2));
        let mut rows = rows(&[5, 3]);
        rows[0].others = vec![MessageId(2)];
        selection.retain(&rows);
        assert_eq!(marked(&selection, &rows), [5]);
        assert_eq!(selection.next(&rows), Some(1));
    }

    #[test]
    fn rows_that_left_are_forgotten() {
        let mut selection = Selection::default();
        selection.click(MessageId(2));
        selection.retain(&rows(&[1, 3]));
        assert_eq!(selection, Selection::default());
    }
}
