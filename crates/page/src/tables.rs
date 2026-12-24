//! Two things about tables that mails rely on and the renderer does otherwise.

use blitz_dom::{BaseDocument, ElementData, NodeId};
use style::values::specified::box_::DisplayInside;

use crate::Fix;

/// Gives columns the widths that the mail asks for in percent.
///
/// The renderer reads them only in tables with a fixed layout and otherwise goes by
/// the content, so three equal columns of a shop would all differ.
pub fn share_width(document: &BaseDocument) -> Vec<Fix> {
    let mut fixes = Vec::new();
    for table in all(document, "table") {
        let Some(cells) = shared_cells(document, table) else {
            continue;
        };
        fixes.push((table, "table-layout", "fixed".into()));
        // Otherwise the space inside a cell is added to its share.
        let cells = cells.into_iter();
        fixes.extend(cells.map(|cell| (cell, "box-sizing", "border-box".into())));
    }
    fixes
}

/// On narrow screens many mails turn cells into blocks, which then stand below each
/// other. The renderer would drop them.
pub fn stack(document: &BaseDocument) -> Vec<Fix> {
    let mut fixes = Vec::new();
    for table in all(document, "table") {
        let rows = rows(document, table);
        let inside = |id: &NodeId| Some(document.get_node(*id)?.display_style()?.inside());
        let mut cells: Vec<NodeId> = rows.iter().flat_map(|&row| cells(document, row)).collect();
        // Hidden ones often held only the space between the others.
        cells.retain(|cell| inside(cell).is_some_and(|inside| inside != DisplayInside::None));
        let is_loose = |cell: &NodeId| inside(cell) != Some(DisplayInside::TableCell);
        let loose: Vec<NodeId> = cells.iter().copied().filter(is_loose).collect();
        if loose.is_empty() {
            continue;
        }
        if loose.len() < cells.len() {
            // Half a table cannot be shown, so it stays a whole one.
            fixes.extend(
                loose
                    .into_iter()
                    .map(|cell| (cell, "display", "table-cell".into())),
            );
            continue;
        }
        let parts = children(document, table);
        let parts = parts.into_iter().filter(|&part| is_part(document, part));
        let blocks = parts.chain(rows).chain([table]);
        fixes.extend(blocks.map(|block| (block, "display", "block".into())));
    }
    fixes
}

/// The cells of the first row, if they share out the whole width of the table.
fn shared_cells(document: &BaseDocument, table: NodeId) -> Option<Vec<NodeId>> {
    width(document.get_node(table)?.element_data()?)?;
    let cells = cells(document, *rows(document, table).first()?);
    let share = |&cell: &NodeId| -> Option<f32> {
        let width = width(document.get_node(cell)?.element_data()?)?;
        width.strip_suffix('%')?.trim().parse().ok()
    };
    let shares: Option<Vec<f32>> = cells.iter().map(share).collect();
    let sum: f32 = shares?.iter().sum();
    (cells.len() > 1 && (95.0..=101.0).contains(&sum)).then_some(cells)
}

fn all(document: &BaseDocument, tag: &str) -> Vec<NodeId> {
    let found = document.query_selector_all(tag).unwrap_or_default();
    found.into_iter().collect()
}

fn cells(document: &BaseDocument, row: NodeId) -> Vec<NodeId> {
    let mut cells = children(document, row);
    cells.retain(|&cell| is(document, cell, "td") || is(document, cell, "th"));
    cells
}

fn rows(document: &BaseDocument, table: NodeId) -> Vec<NodeId> {
    let parts = children(document, table).into_iter();
    let rows = parts.flat_map(|part| match is_part(document, part) {
        true => children(document, part),
        false => vec![part],
    });
    rows.filter(|&row| is(document, row, "tr")).collect()
}

fn is_part(document: &BaseDocument, id: NodeId) -> bool {
    let parts = ["tbody", "thead", "tfoot"];
    parts.iter().any(|name| is(document, id, name))
}

fn is(document: &BaseDocument, id: NodeId, tag: &str) -> bool {
    let element = document.get_node(id).and_then(|node| node.element_data());
    element.is_some_and(|element| &*element.name.local == tag)
}

fn children(document: &BaseDocument, id: NodeId) -> Vec<NodeId> {
    let node = document.get_node(id);
    node.map(|node| node.children.to_vec()).unwrap_or_default()
}

/// The width of an element, from its style or else its attribute.
fn width(element: &ElementData) -> Option<String> {
    let of = |name: &str| {
        let mut all = element.attrs().iter();
        all.find(|one| &*one.name.local == name)
            .map(|one| one.value.to_lowercase())
    };
    let style = of("style").unwrap_or_default();
    let mut rules = style.rsplit(';').filter_map(|rule| rule.split_once(':'));
    let styled = rules.find(|(name, _)| name.trim() == "width");
    let width = styled.map(|(_, value)| value.replace("!important", ""));
    let width = width.or_else(|| of("width"))?.trim().to_owned();
    (!width.is_empty() && width != "auto").then_some(width)
}
