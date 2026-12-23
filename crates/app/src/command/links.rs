use barre_core::mime::{Block, Link, Span};

/// More than this no one picks from a list.
const MOST: usize = 200;

/// Every link of a message with its text, in reading order, each once.
pub fn links(blocks: &[Block]) -> Vec<(String, Link)> {
    let mut found = Vec::new();
    collect(blocks, &mut found);
    found
}

fn collect(blocks: &[Block], found: &mut Vec<(String, Link)>) {
    for block in blocks {
        match block {
            Block::Paragraph(spans) | Block::Heading(_, spans) => add(spans, found),
            Block::List { items, .. } => items.iter().for_each(|item| collect(item, found)),
            Block::Quote(inner) => collect(inner, found),
            Block::Table(rows) => rows.iter().flatten().for_each(|cell| collect(cell, found)),
            Block::Code(_) | Block::Image(_) | Block::Rule => {}
        }
    }
}

fn add(spans: &[Span], found: &mut Vec<(String, Link)>) {
    for span in spans {
        let Some(link) = &span.link else { continue };
        let known = found
            .iter()
            .any(|(text, other)| other.url == link.url && *text == span.text);
        if !known && found.len() < MOST {
            found.push((span.text.clone(), link.clone()));
        }
    }
}
