use blitz_dom::NodeId;
use blitz_html::HtmlDocument;

use crate::pictures::Pictures;
use crate::{attribute, shown};

/// Pictures that somebody would see, but that are not here.
pub fn pictures(document: &HtmlDocument, pictures: &Pictures) -> Vec<(NodeId, String)> {
    let images = document.query_selector_all("img[src]").unwrap_or_default();
    let images = images.into_iter().filter_map(|id| {
        let of_image = |name: &str| attribute(document, id, name);
        let url = pictures.refused(of_image("src")?)?;
        let seen = shown::is_shown(document, id)
            && !shown::is_pixel(document, id)
            && !barre_mime::is_pixel(of_image);
        seen.then_some((id, url))
    });
    images.collect()
}

/// A missing picture is a gray box of its size, so that the mail keeps its shape.
pub fn show_frames(document: &mut HtmlDocument, missing: &[(NodeId, String)]) -> bool {
    for (id, _) in missing {
        let Some(place) = document.get_client_bounding_rect(*id) else {
            continue;
        };
        let asked = |name: &str| {
            let value = attribute(document, *id, name)?.trim();
            value.trim_end_matches("px").parse::<f64>().ok()
        };
        let (width, height) = (asked("width"), asked("height"));
        let shrunk = width
            .filter(|&width| width > 0.0)
            .map_or(1.0, |width| place.width / width);
        let height = height.map(|height| height * shrunk.min(1.0));
        document.set_style_property(*id, "background-color", "#EDEDED");
        if place.height < 1.0 {
            // Wide ones are usually banners.
            let height = height.unwrap_or((place.width * 0.4).clamp(0.0, 240.0));
            document.set_style_property(*id, "height", &format!("{height}px"));
        }
    }
    !missing.is_empty()
}
