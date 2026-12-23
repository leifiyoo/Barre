//! Blocks that contain other blocks, while they are collected.

use super::table::Table;
use crate::{Block, TableRow};

pub enum Kind {
    Quote,
    List {
        ordered: bool,
        items: Vec<Vec<Block>>,
    },
    Item,
    Table(Table),
    Row(TableRow),
    Cell {
        header: bool,
    },
}

struct Frame {
    kind: Kind,
    blocks: Vec<Block>,
}

#[derive(Default)]
pub struct Frames {
    open: Vec<Frame>,
    done: Vec<Block>,
}

/// Deeper lists, quotes and tables continue on the last level. The window draws
/// them inside each other, and each level needs room and stack.
const DEEPEST: usize = 24;

impl Frames {
    /// False if it is too deep. Then there is nothing to close either.
    pub fn open(&mut self, kind: Kind) -> bool {
        if self.open.len() >= DEEPEST {
            return false;
        }
        if let Kind::Cell { header: true } = kind {
            let mut tables = self.open.iter_mut().rev();
            let table = tables.find_map(|frame| match &mut frame.kind {
                Kind::Table(table) => Some(table),
                _ => None,
            });
            if let Some(table) = table {
                table.header = true;
            }
        }
        self.open.push(Frame {
            kind,
            blocks: Vec::new(),
        });
        true
    }

    pub fn close(&mut self) {
        let Some(Frame { kind, blocks }) = self.open.pop() else {
            return;
        };
        let parent = self.open.last_mut().map(|frame| &mut frame.kind);
        match (kind, parent) {
            (Kind::Item, Some(Kind::List { items, .. })) => {
                items.extend((!blocks.is_empty()).then_some(blocks));
            }
            (Kind::Cell { .. }, Some(Kind::Row(cells))) => cells.push(blocks),
            (Kind::Row(cells), Some(Kind::Table(table))) => {
                table.rows.extend((!cells.is_empty()).then_some(cells));
                self.extend(blocks);
            }
            (Kind::Quote, _) => {
                if !blocks.is_empty() {
                    self.push(Block::Quote(blocks));
                }
            }
            (Kind::List { ordered, items }, _) => {
                self.extend(blocks);
                if !items.is_empty() {
                    self.push(Block::List { ordered, items });
                }
            }
            (Kind::Table(table), _) => {
                self.extend(blocks);
                self.extend(table.finish());
            }
            (Kind::Row(cells), _) => {
                self.extend(blocks);
                self.extend(cells.into_iter().flatten().collect());
            }
            (Kind::Item | Kind::Cell { .. }, _) => self.extend(blocks),
        }
    }

    pub fn push(&mut self, block: Block) {
        match self.open.last_mut() {
            Some(frame) => frame.blocks.push(block),
            None => self.done.push(block),
        }
    }

    fn extend(&mut self, blocks: Vec<Block>) {
        for block in blocks {
            self.push(block);
        }
    }

    pub fn finish(mut self) -> Vec<Block> {
        while !self.open.is_empty() {
            self.close();
        }
        self.done
    }
}
