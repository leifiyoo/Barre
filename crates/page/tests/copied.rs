//! What can be marked in a drawn page, and with that copied.

use std::collections::HashMap;

use barre_page::{Look, draw};

const LOOK: Look = Look {
    width: 600.0,
    scale: 1.0,
    strip_tracking: true,
};

fn lines(html: &str) -> Vec<String> {
    let drawn = draw(html, HashMap::new(), LOOK);
    let drawn = drawn.unwrap_or_else(|error| panic!("{html}: {error}"));
    drawn.lines.into_iter().map(|line| line.text).collect()
}

/// A line under it, through it or behind it is seen, the words are not.
#[test]
fn a_line_or_a_pattern_does_not_make_hidden_letters_copyable() {
    for html in [
        "<u style='color:#000'><span style='color:#fff'>HIDDEN</span></u>",
        "<span style='color:#fff;text-decoration:underline #000'>HIDDEN</span>",
        "<span style='color:#fff;text-decoration:line-through red'>HIDDEN</span>",
        // The bar lies below the letters and inside the place of each.
        "<div style='color:#fff;font-size:40px;line-height:60px;\
         background:linear-gradient(#fff 50px,#000 50px)'>HIDDEN</div>",
    ] {
        assert!(lines(html).is_empty(), "{html}: {:?}", lines(html));
    }
}

#[test]
fn letters_that_can_be_read_stay() {
    for html in [
        "<u>Seen</u>",
        "<s style='text-decoration-color:red'>Seen</s>",
        "<span style='color:#fff;text-shadow:1px 1px 0 #000'>Seen</span>",
        "<div style='color:#fff;background:linear-gradient(#000,#222)'>Seen</div>",
    ] {
        assert_eq!(lines(html), ["Seen"], "{html}");
    }
}
