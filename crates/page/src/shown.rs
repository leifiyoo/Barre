//! What somebody would see of a page. A mail must not show one thing and have
//! another one judged.

use std::collections::HashSet;

use blitz_dom::{BaseDocument, CopyStyleGetters, Node, NodeData, NodeId};
use style::computed_values::visibility::T as Visibility;
use style::properties::ComputedValues;
use style::url::ComputedUrl;
use style::values::computed::{LengthPercentage, MaxSize, Overflow, Size};
use style::values::generics::image::Image;
use style::values::specified::box_::DisplayInside;

/// Smaller letters are there for programs.
const SMALLEST_TEXT: f32 = 4.0;
/// Such a picture only reports that the mail was opened.
const PIXEL: f32 = 2.0;
const DEEPEST: usize = 1_000;

/// Whether an element and everything around it can be seen.
pub fn is_shown(document: &BaseDocument, id: NodeId) -> bool {
    let style = document.get_node(id).and_then(|node| node.primary_styles());
    // Something inside a hidden box can be visible again, so only its own counts.
    if style.is_none_or(|style| style.clone_visibility() != Visibility::Visible) {
        return false;
    }
    let mut place = Some(id);
    for _ in 0..DEEPEST {
        let Some(node) = place.and_then(|id| document.get_node(id)) else {
            return true;
        };
        if hides_all(node) {
            return false;
        }
        place = node.parent;
    }
    false
}

/// What the boxes around an element leave of the page: left, top, right and bottom.
/// Whatever lies outside is cut off.
pub fn window(document: &BaseDocument, id: NodeId) -> [f32; 4] {
    let mut window = [f32::MIN, f32::MIN, f32::MAX, f32::MAX];
    let mut place = Some(id);
    for _ in 0..DEEPEST {
        let Some(node) = place.and_then(|id| document.get_node(id)) else {
            break;
        };
        place = node.parent;
        let Some(style) = node.primary_styles() else {
            continue;
        };
        let Some(edge) = document.get_client_bounding_rect(node.id) else {
            continue;
        };
        if style.clone_overflow_x() != Overflow::Visible {
            window[0] = window[0].max(edge.x as f32);
            window[2] = window[2].min((edge.x + edge.width) as f32);
        }
        if style.clone_overflow_y() != Overflow::Visible {
            window[1] = window[1].max(edge.y as f32);
            window[3] = window[3].min((edge.y + edge.height) as f32);
        }
    }
    window
}

/// Whether nothing inside an element can be seen.
pub fn hides_all(node: &Node) -> bool {
    if !matches!(node.data, NodeData::Element(_)) {
        return false;
    }
    // Nothing inside `display: none` gets a style.
    let Some(style) = node.primary_styles() else {
        return true;
    };
    let display = style.clone_display();
    // Neither inline text nor a row of a table is ever cut off, and a box can be
    // larger than it was asked to be.
    let cuts = matches!(
        display.inside(),
        DisplayInside::Flow
            | DisplayInside::FlowRoot
            | DisplayInside::Flex
            | DisplayInside::Grid
            | DisplayInside::Table
            | DisplayInside::TableCell
    );
    let size = node.final_layout().size;
    let [width, height] = most(&style);
    // One direction can be cut while text spills out in the other.
    let gone = |overflow, size: f32, most: Option<f32>| {
        overflow != Overflow::Visible && size < 1.0 && most.is_some_and(|size| size < 1.0)
    };
    let closed = gone(style.clone_overflow_x(), size.width, width)
        || gone(style.clone_overflow_y(), size.height, height);
    display.is_none()
        || style.clone_opacity() < 0.05
        || (cuts && !display.is_inline_flow() && closed)
}

/// Whether text right inside this element can be read.
pub fn has_text(document: &BaseDocument, id: NodeId) -> bool {
    let style = document.get_node(id).and_then(|node| node.primary_styles());
    style.is_some_and(|style| size_of_text(&style) >= SMALLEST_TEXT) && is_shown(document, id)
}

pub fn size_of_text(style: &ComputedValues) -> f32 {
    style.get_font().font_size.used_size().px()
}

/// A picture that nobody would miss.
pub fn is_pixel(document: &BaseDocument, id: NodeId) -> bool {
    let style = document.get_node(id).and_then(|node| node.primary_styles());
    let by_style = style.and_then(|style| most(&style).into_iter().flatten().reduce(f32::min));
    let place = document.get_client_bounding_rect(id);
    let by_place = place.is_some_and(|place| {
        let side = place.width.min(place.height) as f32;
        side > 0.0 && side <= PIXEL
    });
    by_place || by_style.is_some_and(|size| size <= PIXEL)
}

/// The pictures behind the content that can be seen.
pub fn backgrounds(document: &BaseDocument, missing: &mut HashSet<String>) -> Vec<String> {
    let mut found = Vec::new();
    if missing.is_empty() {
        return found;
    }
    for id in document.query_selector_all("*").unwrap_or_default() {
        let Some(style) = document.get_node(id).and_then(|node| node.primary_styles()) else {
            continue;
        };
        let images = &style.get_background().background_image.0;
        let addresses = || {
            images.iter().filter_map(|image| match image {
                Image::Url(ComputedUrl::Valid(url)) => Some(url.as_str()),
                _ => None,
            })
        };
        if !addresses().any(|url| missing.contains(url))
            || is_pixel(document, id)
            || !is_shown(document, id)
        {
            continue;
        }
        let place = document.get_client_bounding_rect(id);
        if place.is_some_and(|place| place.width >= 1.0 && place.height >= 1.0) {
            found.extend(addresses().filter_map(|url| missing.take(url)));
            if missing.is_empty() {
                break;
            }
        }
    }
    found
}

/// The most that the style allows for the width and the height, if it says so.
fn most(style: &ComputedValues) -> [Option<f32>; 2] {
    let size = |size: &Size| match size {
        Size::LengthPercentage(size) => pixels(&size.0),
        _ => None,
    };
    let largest = |size: &MaxSize| match size {
        MaxSize::LengthPercentage(size) => pixels(&size.0),
        _ => None,
    };
    let place = style.get_position();
    let least =
        |size: Option<f32>, limit: Option<f32>| size.into_iter().chain(limit).reduce(f32::min);
    [
        least(size(&place.width), largest(&place.max_width)),
        least(size(&place.height), largest(&place.max_height)),
    ]
}

fn pixels(length: &LengthPercentage) -> Option<f32> {
    length.to_length().map(|length| length.px())
}
