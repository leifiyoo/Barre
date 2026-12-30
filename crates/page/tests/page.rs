//! The renderer with mails that want something from it.

use std::collections::HashMap;

use barre_mime::{LinkWarning, Page, Place};
use barre_page::{Look, PageError, draw};

const LOOK: Look = Look {
    width: 600.0,
    scale: 1.0,
    strip_tracking: true,
};

fn page(html: &str) -> Page {
    let drawn = draw(html, HashMap::new(), LOOK);
    let page = drawn.unwrap_or_else(|error| panic!("{html}: {error}"));
    let bitmap = &page.bitmap;
    assert_eq!(
        bitmap.rgba.len(),
        (bitmap.width * bitmap.height * 4) as usize
    );
    page
}

fn color(page: &Page, x: u32, y: u32) -> [u8; 3] {
    let start = ((y * page.bitmap.width + x) * 4) as usize;
    let [red, green, blue] = page.bitmap.rgba[start..start + 3] else {
        panic!("outside of the page");
    };
    [red, green, blue]
}

fn picture(width: u32, height: u32) -> Vec<u8> {
    let red = image::RgbaImage::from_pixel(width, height, image::Rgba([255, 0, 0, 255]));
    let mut file = std::io::Cursor::new(Vec::new());
    assert!(red.write_to(&mut file, image::ImageFormat::Png).is_ok());
    file.into_inner()
}

#[test]
fn colors_and_sizes_are_those_of_the_mail() {
    let page = page(
        "<body style='margin:0;background:#00FF00'><div style='height:50px;width:300px;background:#0000FF'></div><div style='height:50px'></div>",
    );
    assert_eq!((page.width, page.height), (600.0, 100.0));
    assert_eq!(color(&page, 10, 10), [0, 0, 255]);
    assert_eq!(color(&page, 400, 10), [0, 255, 0]);
    assert_eq!(color(&page, 10, 90), [0, 255, 0]);
}

#[test]
fn a_page_without_a_color_is_white() {
    assert_eq!(color(&page("<p>Hello</p>"), 599, 0), [255, 255, 255]);
}

#[test]
fn a_picture_is_shown_if_it_is_here_and_named_if_not() {
    let html = "<body style='margin:0'><img src='https://a.example/a.png' width='100' height='40'>";
    let without = page(html);
    assert_eq!(without.missing, ["https://a.example/a.png"]);
    assert_eq!(color(&without, 50, 20), [0xED, 0xED, 0xED]);
    let files = HashMap::from([("https://a.example/a.png".to_owned(), picture(10, 4))]);
    let with = draw(html, files, LOOK).unwrap();
    assert!(with.missing.is_empty());
    assert_eq!(color(&with, 50, 20), [255, 0, 0]);
}

#[test]
fn a_background_is_asked_for_too() {
    let page = page("<div style=\"height:40px;background:url('https://a.example/b.png')\">x</div>");
    assert_eq!(page.missing, ["https://a.example/b.png"]);
}

#[test]
fn the_same_missing_picture_is_only_listed_once() {
    let page = page(
        r#"<div style="height:40px;background-image:url('https://a.example/b.png'),url('https://a.example/b.png')">x</div>
        <img src='https://a.example/b.png' width=30 height=30>"#,
    );
    assert_eq!(page.missing, ["https://a.example/b.png"]);
}

#[test]
fn nobody_hears_of_pictures_that_only_report() {
    let page = page(
        "<p>Hi</p><img src='https://t.example/1' width=1 height=1>
        <img src='https://t.example/2' style='width:1px'>
        <div style='display:none'><img src='https://t.example/3'></div>
        <style>.dot{width:1px;height:1px} .flat{max-height:0;overflow:hidden}
        .back{background-image:url(https://t.example/4)} .off{display:none}</style>
        <img class=dot src='https://t.example/5'>
        <div class=flat><img src='https://t.example/6' width=100 height=100></div>
        <div class='back dot'></div><div class='back off'>x</div><div class='back flat'>x</div>
        <img src='file:///C:/Windows/win.ini'><img src='//server/share/x.png'>",
    );
    assert_eq!(page.missing, Vec::<String>::new());
}

#[test]
fn a_damaged_picture_leaves_the_rest() {
    let files = HashMap::from([
        ("part:1".to_owned(), vec![1, 2, 3]),
        ("part:2".to_owned(), Vec::new()),
    ]);
    let html = "<img src='part:1'><img src='part:2'><p>Text</p>";
    assert!(draw(html, files, LOOK).unwrap().height > 10.0);
}

#[test]
fn a_large_picture_is_made_smaller() {
    let files = HashMap::from([("part:1".to_owned(), picture(3_000, 2_000))]);
    let html = "<body style='margin:0'><img src='part:1' style='width:300px'>";
    let page = draw(html, files, LOOK).unwrap();
    assert_eq!(color(&page, 150, 100), [255, 0, 0]);
}

#[test]
fn links_have_a_place_and_are_judged() {
    let page = page(
        "<body style='margin:0'><a href='https://evil.example/?utm_source=a' style='display:block;height:30px'>paypal.com</a>
        <a href='https://shop.example/'><table><tr><td>Shop</td></tr></table></a>
        <a href='javascript:alert(1)'>x</a><a href='https://hidden.example' style='display:none'>x</a>",
    );
    let [bad, good] = page.links.as_slice() else {
        panic!("{:?}", page.links);
    };
    assert_eq!(
        bad.places,
        [Place {
            x: 0.0,
            y: 0.0,
            width: 600.0,
            height: 30.0
        }]
    );
    assert_eq!(bad.link.url, "https://evil.example/");
    assert_eq!(bad.link.warning, Some(LinkWarning::TextNamesOtherHost));
    assert_eq!((good.text.as_str(), good.link.warning), ("Shop", None));
    assert!(good.places[0].width > 1.0 && good.places[0].height > 1.0);
}

#[test]
fn a_style_sheet_cannot_add_text_or_cover_a_link() {
    let page = page(
        "<style>a::after{content:'paypal.com';display:block;height:500px}
        .over{position:fixed;top:0;left:0;height:20px}</style>
        <body style='margin:0'><a href='https://a.example'>x</a><div class=over>y</div>",
    );
    assert!(page.height < 100.0, "{}", page.height);
}

#[test]
fn columns_share_the_width_as_the_mail_asks() {
    let cell =
        |color: &str, word: &str| format!("<td width='33%' bgcolor={color} height=20>{word}</td>");
    let cells = cell("red", "a") + &cell("lime", &"long ".repeat(30)) + &cell("blue", "b");
    let page = page(&format!(
        "<body style='margin:0'><table width='100%' cellspacing=0 cellpadding=0><tr>{cells}</table>"
    ));
    assert_eq!(color(&page, 190, 3), [255, 0, 0]);
    assert_eq!(color(&page, 410, 3), [0, 0, 255]);
    assert_eq!(page.width, 600.0);
}

#[test]
fn cells_that_become_blocks_stand_below_each_other() {
    let page = page(
        "<style>td{display:block}</style><body style='margin:0'>
        <table width='100%' cellspacing=0 cellpadding=0><tr><td bgcolor=red height=30>a</td>
        <td bgcolor=blue height=30>b</td></tr></table>",
    );
    assert_eq!(color(&page, 500, 15), [255, 0, 0]);
    assert_eq!(color(&page, 500, 45), [0, 0, 255]);
}

#[test]
fn stacked_cells_survive_inside_another_table() {
    let page = page(
        "<style>.a{display:block;width:100%}.gap{display:none}</style><body style='margin:0'>
        <table width='100%'><tr><td><table width='100%'><tr><td class=a width='50%' height=50>a</td>
        <td class=gap>-</td><td class=a width='50%' height=50>b</td></tr></table></td></tr></table>",
    );
    assert!(page.height > 100.0, "{}", page.height);
}

fn warning(html: &str) -> Option<LinkWarning> {
    let links = page(html).links;
    let [link, ..] = links.as_slice() else {
        panic!("no link in {html}");
    };
    link.link.warning
}

#[test]
fn hidden_letters_do_not_split_the_name_of_a_host() {
    for style in [
        "visibility:hidden",
        "opacity:0",
        "font-size:0",
        "font-size:1px",
        "display:none",
        "display:inline-block;width:0;overflow:hidden",
        "display:inline-table;table-layout:fixed;width:0;height:0;overflow:hidden",
    ] {
        let html = format!(
            "<style>.x{{{style}}}</style><a href='https://evil.example'>paypal<b class=x> - </b>.com</a>"
        );
        assert_eq!(
            warning(&html),
            Some(LinkWarning::TextNamesOtherHost),
            "{style}"
        );
    }
    // None of these hides anything.
    for style in [
        "overflow:hidden;height:0",
        "overflow:hidden;height:0;min-height:20px;display:block",
        "display:contents;overflow:hidden;height:0",
    ] {
        let html = format!("<a href='https://evil.example'><b style='{style}'>paypal.com</b></a>");
        assert_eq!(
            warning(&html),
            Some(LinkWarning::TextNamesOtherHost),
            "{style}"
        );
    }
    // Cut in one direction, the text spills out in the other.
    for style in [
        "display:block;overflow-x:clip;height:0.5px",
        "display:inline-block;overflow-x:clip;height:0.5px",
        "display:inline-block;overflow-y:clip;width:0.5px",
        "display:inline-table;overflow-x:clip;height:0.5px",
    ] {
        let html =
            format!("<a href='https://evil.example'>Go <b style='{style}'>paypal.com</b></a>");
        assert_eq!(
            warning(&html),
            Some(LinkWarning::TextNamesOtherHost),
            "{style}"
        );
    }
    let row = "<a href='https://evil.example'><table><tr style='overflow:hidden;height:0'>\
        <td>paypal.com</td></tr></table></a>";
    assert_eq!(warning(row), Some(LinkWarning::TextNamesOtherHost));
    let honest = "<a href='https://shop.example'>Shop<b style='display:none'>paypal.com</b></a>";
    assert_eq!(warning(honest), None);
}

#[test]
fn text_that_lies_over_a_link_is_judged_too() {
    let link = "<a href='https://evil.example' style='display:block;height:20px'>Hello</a>";
    let over = [
        format!("{link}<div style='margin-top:-20px'>paypal.com</div>"),
        format!("{link}<div style='transform:translateY(-20px)'>paypal.com</div>"),
        format!("<div style='line-height:0'>paypal.com</div>{link}"),
        format!("<style>p{{margin:-20px 0 0!important}}</style>{link}<p>paypal.com</p>"),
        format!("{link}<div style='margin-top:-20px!important;background:url(('>paypal.com</div>"),
        format!("<style>p{{margin:0;line-height:0!important}}</style><p>paypal.com</p>{link}"),
    ];
    // These stay in their own place.
    let more = [
        format!(
            "<style>a{{grid-area:1/1}}</style><div style='display:grid'>\
             <b style='display:contents'>paypal.com</b>{link}</div>"
        ),
        format!(
            "<body style='margin:0;line-height:0'>paypal.com<div style='line-height:1.2'>{link}</div>"
        ),
        format!(
            "<style>a{{grid-area:1/1}}</style><div style='display:grid'>paypal.com{link}</div>"
        ),
        format!("{link}<div style='height:0;display:flex;align-items:flex-end'>paypal.com</div>"),
    ];
    for html in over.into_iter().chain(more) {
        assert_eq!(warning(&html), None, "{html}");
        assert!(page(&html).height >= 35.0, "{html}");
    }
    let over = [
        format!("<div style='height:0'>paypal.com</div>{link}"),
        format!("<div style='height:0'><b>pay</b><i>pal.com</i></div>{link}"),
        format!(
            "{link}<div style='height:0;display:flex;align-items:flex-end'><p style='margin:0'>paypal.com</p></div>"
        ),
    ];
    for html in over {
        assert_eq!(
            warning(&html),
            Some(LinkWarning::TextNamesOtherHost),
            "{html}"
        );
    }
    let below = format!("<p>Pay with paypal.com</p>{link}<p>paypal.com</p>");
    assert_eq!(warning(&below), None);
}

/// Otherwise the links would be checked on another page than the one that is shown.
#[test]
fn what_is_checked_is_what_is_drawn() {
    let html = "<style>.b{display:none} @media (min-height:900px),(min-resolution:1.2dppx)
        {.a{display:none!important} .b{display:block}}</style><body style='margin:0'>
        <a class=a href='https://a.example' style='display:block;height:3000px'>a</a>
        <a class=b href='https://b.example'>b</a>";
    for (scale, host) in [(1.0, "a.example"), (2.0, "b.example")] {
        let page = draw(html, HashMap::new(), Look { scale, ..LOOK }).unwrap();
        assert_eq!(page.links.len(), 1);
        assert_eq!(page.links[0].link.host, host);
        assert_eq!(page.height > 1_000.0, host == "a.example");
        assert!(page.bitmap.height.abs_diff((page.height * scale) as u32) < 2);
    }
}

#[test]
fn a_wide_mail_gets_smaller() {
    let page = page("<table width=1000 bgcolor=blue><tr><td>Hello</td></tr></table>");
    assert!(page.width >= 1000.0, "{}", page.width);
    assert!(page.bitmap.width <= 600, "{}", page.bitmap.width);
}

/// The usual build of a newsletter: a colored table as wide as the window, and in it
/// one of a fixed width.
#[test]
fn a_wide_table_inside_another_makes_the_mail_smaller() {
    let wide = |style: &str| {
        format!(
            "<body style='margin:0'><table width='100%' cellpadding='0' cellspacing='0' bgcolor='#00FF00'>\
             <tr><td align='center' style='padding:20px 16px'>\
             <table width='700' cellpadding='0' cellspacing='0' bgcolor='#0000FF' style='{style}'>\
             <tr><td height='100'>Hello</td></tr></table></td></tr></table>"
        )
    };
    for style in ["", "overflow:hidden"] {
        let page = page(&wide(style));
        assert_eq!(page.width, 732.0, "{style}");
        assert_eq!(page.bitmap.width, 600);
        assert_eq!(color(&page, 597, 60), [0, 255, 0], "{style}");
        assert_eq!(color(&page, 580, 60), [0, 0, 255], "{style}");
    }
}

#[test]
fn a_long_mail_is_less_sharp_and_a_huge_one_is_refused() {
    let look = Look { scale: 2.0, ..LOOK };
    let of = |height: u32| {
        let html = format!("<body style='margin:0'><div style='height:{height}px'>x</div>");
        draw(&html, HashMap::new(), look)
    };
    let long = of(20_000).unwrap().bitmap;
    assert!(long.width < 1_200 && long.rgba.len() <= 60_000_000);
    assert_eq!(of(4_000_000).err(), Some(PageError::TooLong));
    assert_eq!(draw("", HashMap::new(), look).err(), None);
}

#[test]
fn strange_numbers_and_broken_html_do_no_harm() {
    for html in [
        "<table width=99999999999 height=-5><tr><td colspan=100000 rowspan=100000>x",
        "<div style='width:1e30px;height:1e30px;margin:-1e30px'>x</div>",
        "<div style='font-size:9000px'>x</div>",
        "<img width=1e9 height=1e9 src='https://a.example/a.png'>",
        "<a href='https://a.example'><a href='https://b.example'>x",
        "<style>a{color:</style><style>*{display:none}</style><p>x",
        "&#x1F600; \u{5B57} \u{0E01} \u{0905} \u{05D0} \u{202E}abc",
        "<ul><li><ol start=-5><li value=99999999999>x",
    ] {
        // Refused is fine. A page that is too large for the pipe is not.
        if let Ok(page) = draw(html, HashMap::new(), LOOK) {
            assert!(page.bitmap.rgba.len() <= 60_000_000, "{html}");
        }
    }
    let look = Look {
        width: f32::NAN,
        scale: f32::INFINITY,
        strip_tracking: false,
    };
    assert!(draw("<p>x</p>", HashMap::new(), look).is_ok());
}

/// Such a mail made simpler readers run out of stack.
#[test]
fn deep_mails_are_drawn_or_refused() {
    let inside = std::thread::Builder::new().stack_size(16 * 1024 * 1024);
    let done = inside.spawn(|| {
        let deep = "<div>".repeat(400);
        let tables = "<table><tr><td>".repeat(30);
        draw(&deep, HashMap::new(), LOOK).is_ok() | draw(&tables, HashMap::new(), LOOK).is_ok()
    });
    assert!(done.unwrap().join().is_ok());
}

#[test]
fn the_text_comes_with_its_place() {
    let drawn = page(
        "<body style='margin:0'><p style='margin:0;width:90px;font-size:16px'>One <b>two</b> \
         three four</p><p style='display:none'>Hidden</p><p style='color:transparent'>None</p>\
         <table><tr><td>Left</td><td>Right</td></tr></table></body>",
    );
    let lines: Vec<_> = drawn.lines.iter().map(|line| line.text.trim()).collect();
    assert_eq!(lines, ["One two", "three four", "Left", "Right"]);
    assert!(drawn.lines[0].goes_on && !drawn.lines[1].goes_on);
    assert!(drawn.lines[1].top >= drawn.lines[0].top + drawn.lines[0].height * 0.8);
    for line in &drawn.lines {
        let bytes: usize = line.letters.iter().map(|one| usize::from(one.bytes)).sum();
        assert_eq!(bytes, line.text.len());
        assert!(line.height > 10.0 && line.height < 40.0, "{line:?}");
        let ends = line.letters.windows(2);
        assert!(
            ends.into_iter()
                .all(|two| two[1].left >= two[0].right - 0.5)
        );
    }
}

/// Otherwise it would be copied along with the words around it.
#[test]
fn text_that_nobody_sees_is_not_offered() {
    let drawn = page(
        "<body style='margin:0;background:#fff'><p>Seen</p>\
         <p style='color:#fff'>White</p><p style='color:#fefefe'>Nearly</p>\
         <p style='font-size:1px'>Tiny</p>\
         <p style='line-height:12px;margin:0;color:#fff'>Between</p>\
         <div style='width:200px;height:20px;overflow:hidden;line-height:20px'>First<br>Cut</div>\
         <p style='line-height:20px;margin:0'>Below</p></body>",
    );
    let lines: Vec<_> = drawn.lines.iter().map(|line| line.text.trim()).collect();
    assert_eq!(lines, ["Seen", "First", "Below"]);
}

/// Gmail and iCloud set text without a font in a sans serif, not in Times.
#[test]
fn text_without_a_font_is_sans_serif() {
    let picture = |style: &str| {
        let html = format!("<table><tr><td style='{style}'>Sample text</td></tr></table>");
        let drawn = draw(&html, HashMap::new(), LOOK);
        drawn
            .unwrap_or_else(|error| panic!("{html}: {error}"))
            .bitmap
    };
    assert!(picture("") == picture("font-family:Arial"));
    assert!(picture("") != picture("font-family:serif"));
}
