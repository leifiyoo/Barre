//! The few parts of a `style` attribute that change what a text means.

/// `None` means the style does not say.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Style {
    /// The mail does not want this to be seen, so neither do we show it. It is
    /// the usual place for tracking pixels and for text that fools filters.
    pub hidden: bool,
    /// Too small to read. An element inside can be larger again.
    pub tiny: Option<bool>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: bool,
    pub strike: bool,
    pub width: Option<f32>,
    pub height: Option<f32>,
}

pub fn read(style: &str) -> Style {
    let mut found = Style::default();
    for rule in style.split(';') {
        let Some((name, value)) = rule.split_once(':') else {
            continue;
        };
        let value = value.to_lowercase();
        let value = value.trim().trim_end_matches("!important").trim();
        match name.trim().to_lowercase().as_str() {
            "display" => found.hidden |= value == "none",
            "visibility" => found.hidden |= value == "hidden",
            "opacity" => found.hidden |= value.parse::<f32>().is_ok_and(|value| value <= 0.0),
            "max-height" => found.hidden |= pixels(value).is_some_and(|size| size <= 0.0),
            "font-size" => found.tiny = Some(pixels(value).is_some_and(|size| size <= 1.0)),
            "font-weight" => {
                let heavy = value.parse::<f32>().is_ok_and(|weight| weight >= 600.0);
                found.bold = Some(heavy || value.starts_with("bold"));
            }
            "font-style" => found.italic = Some(value == "italic" || value == "oblique"),
            "text-decoration" | "text-decoration-line" => {
                found.underline |= value.contains("underline");
                found.strike |= value.contains("line-through");
            }
            "width" => found.width = pixels(value),
            "height" => found.height = pixels(value),
            _ => {}
        }
    }
    found
}

/// `12px`, `12` and `12.5PX`. Other units depend on things we do not know.
pub fn pixels(value: &str) -> Option<f32> {
    let value = value.trim();
    let number = value.strip_suffix("px").unwrap_or(value).trim();
    number.parse().ok().filter(|size: &f32| size.is_finite())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_text_is_recognized() {
        for style in [
            "display:none",
            "color:red; DISPLAY : None !important",
            "visibility: hidden",
            "opacity:0",
            "opacity: 0.0;",
            "max-height:0;overflow:hidden",
        ] {
            assert!(read(style).hidden, "{style}");
        }
        for style in [
            "display:block",
            "opacity:0.5",
            "max-height:10px",
            "mso-hide:all",
            "",
            ";:;",
        ] {
            assert!(!read(style).hidden, "{style}");
        }
    }

    #[test]
    fn a_tiny_text_can_grow_again() {
        assert_eq!(read("font-size:0").tiny, Some(true));
        assert_eq!(read("font-size:1px").tiny, Some(true));
        assert_eq!(read("font-size:14px").tiny, Some(false));
        assert_eq!(read("font-size:1em").tiny, Some(false));
        assert_eq!(read("color:red").tiny, None);
    }

    #[test]
    fn looks_and_sizes_are_read() {
        let style =
            read("font-weight:700;font-style:italic;text-decoration:underline line-through");
        assert_eq!((style.bold, style.italic), (Some(true), Some(true)));
        assert!(style.underline && style.strike);
        assert_eq!(read("font-weight:normal").bold, Some(false));
        assert_eq!(read("font-weight:400").bold, Some(false));
        let size = read("width:1px;height: 1.5 px");
        assert_eq!((size.width, size.height), (Some(1.0), Some(1.5)));
        assert_eq!(read("width:100%").width, None);
    }
}
