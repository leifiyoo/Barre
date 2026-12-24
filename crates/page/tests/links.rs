//! Mails that try to hide where a link leads, or to put it where nobody expects it.

use std::collections::HashMap;

use barre_mime::{LinkWarning, PageLink};
use barre_page::{Look, PageError, draw};

const EVIL: &str = "https://evil.example/";
const LOOK: Look = Look {
    width: 400.0,
    scale: 1.0,
    strip_tracking: true,
};

fn try_links(html: &str) -> Result<Vec<PageLink>, PageError> {
    let html = format!("<body style='margin:10px;font:16px Arial'>{html}</body>");
    draw(&html, HashMap::new(), LOOK).map(|page| page.links)
}

fn links(html: &str) -> Vec<PageLink> {
    try_links(html).unwrap_or_else(|error| panic!("{html}: {error}"))
}

fn is_marked(html: &str) -> bool {
    let warning = Some(LinkWarning::TextNamesOtherHost);
    links(html).iter().any(|link| link.link.warning == warning)
}

/// Whether two links lie on the same spot.
fn overlap(one: &PageLink, other: &PageLink) -> bool {
    one.places.iter().any(|a| {
        other.places.iter().any(|b| {
            a.x < b.x + b.width - 1.0
                && b.x < a.x + a.width - 1.0
                && a.y < b.y + b.height - 1.0
                && b.y < a.y + a.height - 1.0
        })
    })
}

#[test]
fn a_link_in_two_lines_does_not_cover_its_neighbors() {
    let links = links(&format!(
        "<div style='width:300px'><a href='https://www.paypal.com/'>paypal.com</a> or read \
         <a href='{EVIL}'>our long explanation of the new terms</a></div>"
    ));
    let [good, long] = links.as_slice() else {
        panic!("{links:?}");
    };
    assert_eq!((good.places.len(), long.places.len()), (1, 2));
    assert!(!overlap(good, long), "{links:?}");
    let [first, second] = long.places.as_slice() else {
        panic!("{links:?}");
    };
    assert!(first.x > 100.0 && second.x < 20.0 && second.y > first.y);
}

#[test]
fn text_between_two_parts_of_a_link_is_no_link() {
    let links = links(&format!(
        "<div style='width:300px'><a href='{EVIL}'><i style='float:left'>[</i>\
         <i style='float:right'>]</i></a>Log in at paypal.com</div>"
    ));
    let widths = links[0].places.iter().map(|place| place.width);
    assert!(widths.sum::<f32>() < 40.0, "{links:?}");
}

#[test]
fn a_name_in_pieces_is_read_as_one() {
    let inside = [
        "<b style='display:inline-block'>paypal</b><b style='display:inline-block'>.com</b>",
        "<b style='font-weight:400'>paypal.c</b><b style='display:inline-block;font-weight:400'>om</b>",
        "<span style='float:left'>paypal</span><span style='float:left'>.com</span>",
        "paypal<span style='font-size:4px'> </span>.com",
        "paypal<span style='color:transparent;font-size:4px'>|</span>.com",
    ];
    for inside in inside {
        assert!(
            is_marked(&format!("<a href='{EVIL}'>{inside}</a>")),
            "{inside}"
        );
    }
    let grid = "display:inline-grid;grid-template-columns:auto auto";
    let more = [
        format!("<a href='{EVIL}' style='{grid}'><b>paypal</b><b>.com</b></a>"),
        format!(
            "<table cellpadding=0 cellspacing=0><tr><td><a href='{EVIL}'>paypal</a></td>\
             <td><a href='{EVIL}'>.com</a></td></tr></table>"
        ),
        format!(
            "<div style='display:grid'><a href='{EVIL}' style='grid-area:1/1;display:block'>&nbsp;</a>\
             <div style='grid-area:1/1'>paypal.c<b style='display:inline-block'>om</b></div></div>"
        ),
    ];
    for html in more {
        assert!(is_marked(&html), "{html}");
    }
}

/// Otherwise the user learns to click warnings away.
#[test]
fn honest_links_stay_without_a_warning() {
    let shop = "https://shop.example/";
    for html in [
        format!("<a href='{shop}'>Visit our shop. Company news</a>"),
        format!("<a href='{shop}'><b style='display:inline-block'>Read.</b> <b>More</b></a>"),
        format!(
            "<a href='{shop}'><table><tr><td>Save now.</td><td>At all shops</td>\
             </tr><tr><td>Only today.</td><td>Really</td></tr></table></a>"
        ),
        format!("Pay with paypal.com or <a href='{shop}'>by card</a>"),
        format!("paypal.com/<a href='{shop}'>terms</a>"),
        format!("<a href='{shop}'>shop.example</a>.com is not ours"),
        format!("<a href='{shop}' style='letter-spacing:-0.3px'>A tight headline. In two</a>"),
    ] {
        assert!(!is_marked(&html), "{html}");
    }
}

#[test]
fn negative_spacing_cannot_pull_text_over_a_link() {
    let gap = "&nbsp;".repeat(20);
    for style in ["letter-spacing:-93px", "word-spacing:-95px"] {
        let html = format!(
            "<div><a href='{EVIL}'>{gap}x</a><span style='{style}'>&nbsp;</span>paypal.com</div>"
        );
        let plain = format!("<div><a href='{EVIL}'>{gap}x</a><span>&nbsp;</span>paypal.com</div>");
        assert!(!is_marked(&plain));
        let drawn = |html: &str| {
            let html = format!("<body style='margin:10px;font:16px Arial'>{html}</body>");
            draw(&html, HashMap::new(), LOOK).unwrap().bitmap.rgba
        };
        assert!(drawn(&html) == drawn(&plain), "{style}");
    }
}

/// The space between two words stays one that can be seen.
#[test]
fn a_space_cannot_be_squeezed_away() {
    let end = |style: &str| {
        let html = format!("<a href='{EVIL}' style='{style}'>paypal .com</a>");
        links(&html)[0].places[0].width
    };
    assert_eq!(end("word-spacing:-5px"), end(""));
    assert_eq!(end("letter-spacing:-5px"), end(""));
    assert!(end("letter-spacing:-0.5px") < end(""));
}

/// Characters without a width of their own would walk back even in small steps.
#[test]
fn many_small_steps_back_are_steps_back_too() {
    let gap = "&nbsp;".repeat(20);
    for step in [
        "200A", "200B", "200C", "200D", "2060", "FEFF", "AD", "301", "20DD", "202A",
    ] {
        let steps = format!("&#x{step};").repeat(150);
        let html = format!(
            "<body style='font:16px Arial'><a href='{EVIL}'>{gap}</a>\
             <span style='letter-spacing:-0.79px;color:transparent'>{steps}</span>paypal.com"
        );
        assert!(!is_marked(&html), "{step}");
    }
}

#[test]
fn a_list_cannot_bring_text_in_its_marks() {
    let html = |style: &str| {
        format!(
            "<style>ul{{list-style-type:{style};padding-left:120px}}</style>\
             <a href='{EVIL}'><ul><li>&nbsp;</li></ul></a>"
        )
    };
    let drawn = |style: &str| {
        draw(&html(style), HashMap::new(), LOOK)
            .unwrap()
            .bitmap
            .rgba
    };
    assert!(drawn("'paypal.com'") == drawn("disc"));
    assert!(drawn("symbols(cyclic 'paypal.com')") == drawn("disc"));
    assert!(drawn("square") != drawn("disc"));
}

#[test]
fn a_link_too_deep_to_be_read_is_not_drawn() {
    let deep = |depth: usize| {
        let (open, close) = ("<span>".repeat(depth), "</span>".repeat(depth));
        try_links(&format!("<a href='{EVIL}'>{open}paypal.com{close}</a>"))
    };
    let warning = |depth| deep(depth).map(|links| links[0].link.warning);
    assert_eq!(warning(20), Ok(Some(LinkWarning::TextNamesOtherHost)));
    assert_eq!(warning(210), Err(PageError::Tangled));
}

/// 191,009,246 in letters is "paypal".
#[test]
fn a_list_cannot_spell_a_name_with_its_numbers() {
    let drawn = |style: &str| {
        let html = format!(
            "<ol start=191009246 style='list-style-type:{style};padding-left:150px'><li>\
             <a href='{EVIL}'>.com</a></li></ol>"
        );
        draw(&html, HashMap::new(), LOOK).unwrap().bitmap.rgba
    };
    for style in [
        "lower-alpha",
        "upper-alpha",
        "lower-latin",
        "lower-greek",
        "lower-roman",
    ] {
        assert!(drawn(style) == drawn("decimal"), "{style}");
    }
}
