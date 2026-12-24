//! How wide a mail has to be so that nothing is cut off at the right.

use blitz_dom::{BaseDocument, CopyStyleGetters, ElementData, local_name};
use style::values::computed::Overflow;

use crate::shown;

/// The renderer does not count what sticks out of the cell of a table, and nearly
/// every newsletter is a table inside a cell. So the boxes that get a fixed width
/// in mails are looked at one by one. Around each belongs the space that the boxes
/// around it want to keep free.
pub fn wanted(document: &BaseDocument) -> f32 {
    let mut most = own_measure(document);
    let mut open = vec![(document.root_element().id, 0.0)];
    while let Some((id, around)) = open.pop() {
        let Some(node) = document.get_node(id) else {
            continue;
        };
        // Text has no box of its own.
        let Some(element) = node.element_data() else {
            continue;
        };
        if shown::hides_all(node) {
            continue;
        }
        if has_fixed_width(element)
            && let Some(place) = document.get_client_bounding_rect(id)
        {
            most = most.max((place.x + place.width) as f32 + around);
        }
        // What is cut off inside this box is cut off at any width.
        let cuts = node
            .primary_styles()
            .is_some_and(|style| style.clone_overflow_x() != Overflow::Visible);
        if cuts {
            continue;
        }
        let layout = node.final_layout();
        let around = around + layout.padding.right + layout.border.right;
        open.extend(node.children.iter().map(|&child| (child, around)));
    }
    most.ceil()
}

fn has_fixed_width(element: &ElementData) -> bool {
    [local_name!("table"), local_name!("img"), local_name!("div")].contains(&element.name.local)
}

fn own_measure(document: &BaseDocument) -> f32 {
    let layout = document.root_element().final_layout();
    let body = document.query_selector("body").ok().flatten();
    let body = body.and_then(|id| document.get_node(id));
    let inner = body.map_or(0.0, |body| {
        let layout = body.final_layout();
        layout.location.x
            + layout
                .scrollable_overflow_rect
                .right()
                .max(layout.size.width)
    });
    inner.max(layout.scrollable_overflow_rect.right())
}
