//! Newsletters are built from tables. Only tables with data stay tables.

use crate::{Block, TableRow};

#[derive(Debug, Default)]
pub struct Table {
    pub rows: Vec<TableRow>,
    /// It has a cell that is marked as a heading.
    pub header: bool,
    /// The mail says itself that it is only there for the layout.
    pub layout: bool,
}

/// More columns do not fit next to each other.
const MOST_COLUMNS: usize = 12;
/// A longer cell is a text, not a value.
const LONGEST_VALUE: usize = 80;

impl Table {
    /// The table, or what is in its cells, one after the other.
    pub fn finish(self) -> Vec<Block> {
        if self.is_data() {
            vec![Block::Table(self.rows)]
        } else {
            self.rows.into_iter().flatten().flatten().collect()
        }
    }

    fn is_data(&self) -> bool {
        let columns = self.rows.first().map_or(0, Vec::len);
        let widest = self.rows.iter().map(Vec::len).max().unwrap_or(0);
        if self.layout || self.rows.len() < 2 || !(2..=MOST_COLUMNS).contains(&widest) {
            return false;
        }
        let mut cells = self.rows.iter().flatten();
        self.header && cells.clone().all(|cell| !cell.iter().any(is_large))
            || self.rows.iter().all(|row| row.len() == columns) && cells.all(is_value)
    }
}

fn is_large(block: &Block) -> bool {
    matches!(block, Block::Table(_) | Block::Image(_) | Block::Quote(_))
}

fn is_value(cell: &Vec<Block>) -> bool {
    match cell.as_slice() {
        [] => true,
        [Block::Paragraph(spans)] => {
            spans.iter().map(|span| span.text.len()).sum::<usize>() <= LONGEST_VALUE
        }
        _ => false,
    }
}
