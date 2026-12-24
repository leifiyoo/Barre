use blitz_dom::{BaseDocument, ElementData, NodeId};

/// Gives columns the widths that the mail asks for in percent.
///
/// The renderer reads them only in tables with a fixed layout and otherwise goes by
/// the content, so three equal columns of a shop would all differ.
pub fn settle(document: &mut BaseDocument) {
    let tables = document.query_selector_all("table").unwrap_or_default();
    let mut tables = tables.into_iter().collect::<Vec<NodeId>>();
    tables.retain(|&table| is_split(document, table));
    for table in tables {
        document.set_style_property(table, "table-layout", "fixed");
    }
}

/// Whether the first row shares out the whole width of the table.
fn is_split(document: &BaseDocument, table: NodeId) -> bool {
    let element = |id| document.get_node(id)?.element_data();
    if element(table).is_none_or(|table| width(table).is_none()) {
        return false;
    }
    let children = |id: NodeId| {
        let node = document.get_node(id);
        node.map(|node| node.children.to_vec()).unwrap_or_default()
    };
    let named = |id, name: &str| element(id).is_some_and(|one| &*one.name.local == name);
    let rows = children(table).into_iter().flat_map(|part| {
        match ["tbody", "thead"].iter().any(|name| named(part, name)) {
            true => children(part),
            false => vec![part],
        }
    });
    let Some(row) = rows.into_iter().find(|&row| named(row, "tr")) else {
        return false;
    };
    let cells = children(row).into_iter().filter_map(element);
    let shares: Option<Vec<f32>> = cells
        .map(|cell| width(cell)?.strip_suffix('%')?.trim().parse().ok())
        .collect();
    shares.is_some_and(|shares| {
        let sum: f32 = shares.iter().sum();
        shares.len() > 1 && (95.0..=101.0).contains(&sum)
    })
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
