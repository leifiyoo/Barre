//! The few parts of a `style` attribute that change what a text means.

use std::borrow::Cow;

/// `None` means the style does not say.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Style {
    /// The mail does not want this to be seen, so neither do we show it. It is
    /// the usual place for tracking pixels and for text that fools filters.
    pub hidden: bool,
    /// The same, but an element inside can be visible again.
    pub invisible: Option<bool>,
    /// Too small to read. An element inside can be larger again.
    pub tiny: Option<bool>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: bool,
    pub strike: bool,
    /// Line breaks in the text count, as in `pre`.
    pub breaks: Option<bool>,
    pub width: Option<f32>,
    pub height: Option<f32>,
}

pub fn read(style: &str) -> Style {
    let mut found = Style::default();
    let style = without_comments(style);
    for rule in style.split(';') {
        let Some((name, value)) = rule.split_once(':') else {
            continue;
        };
        let value = value.to_lowercase();
        let value = value.split('!').next().unwrap_or_default().trim();
        match name.trim().to_lowercase().as_str() {
            "display" => found.hidden |= value == "none",
            "visibility" if value != "inherit" => found.invisible = Some(value != "visible"),
            "opacity" => found.hidden |= value.parse::<f32>().is_ok_and(|value| value <= 0.0),
            "max-height" => found.hidden |= length(value).is_some_and(|size| size <= 0.0),
            "font-size" => found.tiny = Some(is_tiny(value)),
            "font" if value != "inherit" => font(value, &mut found),
            "font-weight" => found.bold = Some(is_bold(value)),
            "font-style" => found.italic = Some(is_italic(value)),
            "text-decoration" | "text-decoration-line" => {
                found.underline |= value.contains("underline");
                found.strike |= value.contains("line-through");
            }
            "white-space" if value != "inherit" => {
                let kept = ["pre", "pre-wrap", "pre-line", "break-spaces"];
                found.breaks = Some(kept.contains(&value));
            }
            "width" => found.width = pixels(value),
            "height" => found.height = pixels(value),
            _ => {}
        }
    }
    found
}

fn without_comments(style: &str) -> Cow<'_, str> {
    if !style.contains("/*") {
        return style.into();
    }
    let mut parts = style.split("/*");
    let mut clean = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        clean.push_str(part.split_once("*/").map_or("", |(_, after)| after));
    }
    clean.into()
}

/// `italic bold 14px/20px Arial`: the size is the first length, and everything
/// that is not named goes back to normal.
fn font(value: &str, found: &mut Style) {
    let before_line_height = value.split('/').next().unwrap_or_default();
    let words = || before_line_height.split_whitespace();
    let size = words().find(|word| {
        let number = word.starts_with(|c: char| c.is_ascii_digit() || c == '.');
        // A bare number is a weight, except for zero.
        number && (word.parse::<f32>().is_err() || length(word) == Some(0.0))
    });
    found.tiny = Some(size.is_some_and(is_tiny));
    let look = || words().take_while(|word| Some(*word) != size);
    found.bold = Some(look().any(is_bold));
    found.italic = Some(look().any(is_italic));
}

fn is_tiny(size: &str) -> bool {
    length(size).is_some_and(|size| size <= 1.0)
}

fn is_bold(weight: &str) -> bool {
    weight.starts_with("bold") || weight.parse::<f32>().is_ok_and(|weight| weight >= 600.0)
}

fn is_italic(style: &str) -> bool {
    style == "italic" || style == "oblique"
}

/// Like `pixels`, but zero is zero in every unit.
fn length(value: &str) -> Option<f32> {
    let number = value.trim_end_matches(|c: char| c.is_ascii_alphabetic() || c == '%');
    let zero = number.trim().parse::<f32>().is_ok_and(|size| size == 0.0);
    if zero { Some(0.0) } else { pixels(value) }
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
            "opacity:0",
            "opacity: 0.0;",
            "max-height:0;overflow:hidden",
            "max-height:0em",
            "display:none ! important",
            "display/* a */:none",
            "/* a:b; */display:/**/none",
        ] {
            assert!(read(style).hidden, "{style}");
        }
        assert_eq!(read("visibility: hidden").invisible, Some(true));
        assert_eq!(read("visibility:visible").invisible, Some(false));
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
        for zero in ["0pt", "0em", "0%", "0.0rem"] {
            assert_eq!(
                read(&format!("font-size:{zero}")).tiny,
                Some(true),
                "{zero}"
            );
        }
        assert_eq!(read("font-size:0;font:14px Arial").tiny, Some(false));
        assert_eq!(read("font:bold 0/0 Arial").tiny, Some(true));
        assert_eq!(read("font:700 1em 'A 0'").tiny, Some(false));
        assert_eq!(read("font:caption").tiny, Some(false));
        assert_eq!(read("font:inherit").tiny, None);
        assert_eq!(read("font:italic bold 12px Arial").bold, Some(true));
        assert_eq!(read("font:12px Arial").bold, Some(false));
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
