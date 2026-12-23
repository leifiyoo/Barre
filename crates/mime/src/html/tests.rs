use super::*;
use crate::{ImageRef, Link, Span};

fn blocks(html: &str) -> Vec<Block> {
    let options = HtmlOptions {
        strip_tracking: true,
        parts: HashMap::from([("logo@mail".to_owned(), 4)]),
    };
    to_blocks(html, &options)
}

fn text(text: &str) -> Block {
    Block::Paragraph(vec![Span::plain(text)])
}

fn remote(url: &str, alt: &str) -> Block {
    Block::Image(ImageRef::Remote {
        url: url.into(),
        alt: alt.into(),
    })
}

#[test]
fn nothing_active_is_left() {
    for html in [
        "<script>alert(1)</script>",
        "<ScRiPt src=https://e.example/x.js></sCrIpT>",
        "<style>body{background:url(https://e.example/x)}</style>",
        "<title>hidden</title>",
        "<iframe src='https://e.example'>x</iframe>",
        "<object data='https://e.example'>x</object>",
        "<embed src='https://e.example'>",
        "<svg><script>alert(1)</script><image href='https://e.example/x'/></svg>",
        "<math><mtext></form><form><mglyph><style></math><img src onerror=alert(1)>",
        "<link rel=stylesheet href='https://e.example/x.css'>",
        "<meta http-equiv=refresh content='0;url=https://e.example'>",
        "<base href='https://e.example/'>",
        "<form action='https://e.example'><input name=password value=x><button>Go</button></form>",
        "<textarea>x</textarea><select><option>x</option></select>",
        "<video src='https://e.example/x'></video><audio src='https://e.example/x'></audio>",
        "<!-- <b>x</b> --><!--[if mso]><p>x</p><![endif]-->",
        "<template><p>x</p></template>",
        "<img src='javascript:alert(1)'>",
        "<img src='file:///c:/x.png'><img src='//server/x.png'><img src='data:image/png;base64,AA'>",
        "<div style='background-image:url(https://e.example/x)'></div>",
    ] {
        assert_eq!(blocks(html), [], "{html}");
    }
    let click = "<a href='javascript:alert(1)' onclick='alert(1)'>Click</a>";
    assert_eq!(blocks(click), [text("Click")]);
    // The attribute ends the tag in browsers without scripts. What is left is
    // text, and the picture is gone.
    let trick = "<noscript><p title='</noscript><img src=x onerror=alert(1)>'></noscript>";
    assert_eq!(blocks(trick), [text("'>")]);
    let page = "<html><head><title>x</title></head><body onload=alert(1)>Hi</body></html>";
    assert_eq!(blocks(page), [text("Hi")]);
}

#[test]
fn text_becomes_paragraphs() {
    let html = "<h2>Hello</h2><p>One\n  <b>two</b> &amp; <i>three</i></p>a<br>b<br><br>c<hr>";
    let bold = Span {
        bold: true,
        ..Span::plain("two")
    };
    let italic = Span {
        italic: true,
        ..Span::plain("three")
    };
    let expected = [
        Block::Heading(2, vec![Span::plain("Hello")]),
        Block::Paragraph(vec![Span::plain("One "), bold, Span::plain(" & "), italic]),
        text("a\nb"),
        text("c"),
        Block::Rule,
    ];
    assert_eq!(blocks(html), expected);
    assert_eq!(blocks("<p> </p><p>&nbsp;</p><div><br></div>"), []);
    assert_eq!(blocks("<pre>a\n  b</pre>"), [Block::Code("a\n  b".into())]);
}

#[test]
fn lists_and_quotes_keep_their_shape() {
    let html =
        "<ul><li>a<li>b<ol><li>c</ol></ul><blockquote>q<blockquote>r</blockquote></blockquote>";
    let inner = Block::List {
        ordered: true,
        items: vec![vec![text("c")]],
    };
    let list = Block::List {
        ordered: false,
        items: vec![vec![text("a")], vec![text("b"), inner]],
    };
    let quote = Block::Quote(vec![text("q"), Block::Quote(vec![text("r")])]);
    assert_eq!(blocks(html), [list, quote]);
}

/// Newsletters are built from tables. Only those with data stay tables.
#[test]
fn tables_for_layout_are_taken_apart() {
    let layout = "<table><tr><td><table><tr><td><p>A</p><p>B</p></td></tr></table></td><td>C</td></tr></table>";
    assert_eq!(blocks(layout), [text("A"), text("B"), text("C")]);
    let data = "<table><tr><th>Item<th>Price</tr><tr><td>Tea<td>4 €</tr></table>";
    let row = |a, b| vec![vec![text(a)], vec![text(b)]];
    let table = |first| Block::Table(vec![first, row("Tea", "4 €")]);
    let bold = |text| {
        let bold = Span {
            bold: true,
            ..Span::plain(text)
        };
        vec![Block::Paragraph(vec![bold])]
    };
    assert_eq!(blocks(data), [table(vec![bold("Item"), bold("Price")])]);
    let plain = data.replace("th>", "td>");
    assert_eq!(blocks(&plain), [table(row("Item", "Price"))]);
    let wide = format!(
        "<table>{0}{0}</table>",
        format!("<tr>{}</tr>", "<td>x</td>".repeat(500))
    );
    assert!(
        !blocks(&wide)
            .iter()
            .any(|block| matches!(block, Block::Table(_)))
    );
}

#[test]
fn pictures_are_named_but_never_loaded() {
    let url = "https://a.example/x.png";
    assert_eq!(
        blocks(&format!("<img src='{url}' alt=' A\n photo '>")),
        [remote(url, "A photo")]
    );
    assert_eq!(
        blocks("<img src='CID:logo@mail'><img src='cid:unknown'>"),
        [Block::Image(ImageRef::Inline { part: 4 })]
    );
    // Gmail sends emoji as small pictures.
    let emoji = format!("<p>Hi <img src='{url}' alt='😀' width=20 height=20>!</p>");
    assert_eq!(blocks(&emoji), [text("Hi 😀!")]);
}

#[test]
fn tracking_pixels_are_dropped() {
    for look in [
        "width=1 height=1",
        "width='1px'",
        "height=0",
        "style='width:1px;height:1px'",
        "style='display:none'",
        "style='display:none !important' width=600",
        "hidden",
    ] {
        let html = format!("<img src='https://t.example/p?id=1' {look}>");
        assert_eq!(blocks(&html), [], "{look}");
    }
    let inside = "<div style='display:none'>Preview<img src='https://t.example/p'></div>";
    assert_eq!(blocks(inside), []);
}

#[test]
fn a_text_with_size_zero_is_not_shown_but_its_larger_part_is() {
    let html = "<div style='font-size:0'>secret<span style='font-size:14px'>shown</span></div>";
    assert_eq!(blocks(html), [text("shown")]);
}

#[test]
fn links_judge_their_whole_text() {
    let link = |found: &[Block]| -> Vec<Option<Link>> {
        let Some(Block::Paragraph(spans)) = found.first() else {
            panic!("no paragraph");
        };
        spans.iter().map(|span| span.link.clone()).collect()
    };
    let split = "<a href='https://evil.example/?utm_source=x'>pay<b>pal</b>.com</a>";
    let found = link(&blocks(split));
    assert_eq!(found.len(), 3);
    for one in found.into_iter().flatten() {
        assert_eq!(one.url, "https://evil.example/");
        assert_eq!(one.warning, Some(crate::LinkWarning::TextNamesOtherHost));
    }
    // Hidden text cannot make a link look honest or bad.
    let hidden = "<a href='https://a.example/'><i style='display:none'>b.example</i>Go</a>";
    assert_eq!(link(&blocks(hidden))[0].as_ref().unwrap().warning, None);
}

/// Many buttons are pictures. Without this the link would be lost.
#[test]
fn a_linked_picture_keeps_its_link() {
    let html = "<a href='https://a.example/go'><img src='https://a.example/b.png' alt='Shop'></a>";
    let found = blocks(html);
    assert_eq!(found[0], remote("https://a.example/b.png", "Shop"));
    let Block::Paragraph(spans) = &found[1] else {
        panic!("no link")
    };
    assert_eq!(spans[0].text, "Shop");
    assert_eq!(spans[0].link.as_ref().unwrap().host, "a.example");
}

#[test]
fn characters_that_turn_text_around_are_removed() {
    assert_eq!(blocks("a\u{202E}b\u{0007}c\u{00AD}d"), [text("abcd")]);
}

#[test]
fn a_hostile_size_ends_at_a_limit() {
    fn depth(blocks: &[Block]) -> usize {
        let inner = |block: &Block| match block {
            Block::Quote(inner) => 1 + depth(inner),
            Block::List { items, .. } => {
                1 + items.iter().map(|item| depth(item)).max().unwrap_or(0)
            }
            _ => 0,
        };
        blocks.iter().map(inner).max().unwrap_or(0)
    }
    for tag in [
        "blockquote",
        "div",
        "b",
        "ul><li",
        "table><tr><td",
        "a href='https://a.example'",
    ] {
        let found = blocks(&format!("{}x", format!("<{tag}>").repeat(5_000)));
        assert!(depth(&found) <= 24, "{tag}");
    }
    let many = blocks(&"<p>x</p>".repeat(50_000));
    assert!(many.len() < 21_000);
    let Some(Block::Paragraph(last)) = many.last() else {
        panic!("no end")
    };
    assert_eq!(
        last[0].text,
        "The rest of this message is too long to show."
    );
    // Deep nesting costs the parser much more time than flat text.
    let deep = blocks(&"<ul><li>x".repeat(200_000));
    assert_eq!(deep.last(), many.last());
    let long = blocks(&"ü ".repeat(3_000_000));
    let Some(Block::Paragraph(spans)) = long.first() else {
        panic!("no text")
    };
    assert!(spans[0].text.len() <= 2 * 1024 * 1024);
}

/// The first link in these blocks, or the picture behind it.
fn warning(inside: &str) -> Option<crate::LinkWarning> {
    let found = blocks(&format!("<a href='https://evil.example/'>{inside}</a>"));
    let spans = found.iter().find_map(|block| match block {
        Block::Paragraph(spans) => spans.iter().find_map(|span| span.link.clone()),
        _ => None,
    });
    spans.unwrap().warning
}

#[test]
fn a_link_is_judged_by_what_is_shown() {
    let other = Some(crate::LinkWarning::TextNamesOtherHost);
    for inside in [
        "<img src='https://evil.example/b.png' alt='https://paypal.com'>",
        "<img src='https://evil.example/b.png' alt='paypal.com'> Log in",
        "<img src='https://evil.example/b.png' width=20 alt='paypal.com'>",
        "pay<img src='x' width=20 alt='pal'>.com",
        "paypal<span style='font-size:0'> </span>.com",
        "paypal.com<span style='font-size:0'>:x</span>",
        "paypal.com<br>Log in",
        "paypal<b style='display:none'><br></b>.com",
        "paypal<b style='visibility:hidden'><br></b>.com",
        "<p>paypal.com</p><p>Log in</p>",
        "<b style='visibility:hidden'>x <i style='visibility:visible'>paypal.com</i></b>",
    ] {
        assert_eq!(warning(inside), other, "{inside}");
    }
    for inside in [
        "Go<span style='font-size:0'> paypal.com</span>",
        "Go<img src='x' width=1 height=1 alt='paypal.com'>",
        "<img src='https://evil.example/b.png' alt='Shop'>",
    ] {
        assert_eq!(warning(inside), None, "{inside}");
    }
}

/// Else the parts around it would read as one word that nobody judged.
#[test]
fn a_picture_that_cannot_be_shown_still_ends_the_line() {
    for source in ["", "src='cid:unknown'", "src='file:///x'"] {
        let html = format!("paypal<img {source}>.com");
        assert_eq!(blocks(&html), [text("paypal"), text(".com")], "{source}");
    }
}

/// Newsletters set the size to zero around columns, against gaps between them.
#[test]
fn text_with_a_short_font_style_is_shown() {
    let html = "<table><tr><td style='font-size:0'><div style='font:normal 14px/20px Arial'>\
                Your invoice</div></td></tr></table>";
    assert_eq!(blocks(html), [text("Your invoice")]);
}

#[test]
fn addresses_in_preformatted_text_stay() {
    let found = blocks("<pre>a\n  <a href='https://a.example/x'>here</a>\nb</pre>");
    assert_eq!(
        found,
        [Block::Code("a\n  here <https://a.example/x>\nb".into())]
    );
    let same = blocks("<pre><a href='https://a.example/x'>https://a.example/x</a></pre>");
    assert_eq!(same, [Block::Code("https://a.example/x".into())]);
}

#[test]
fn neighbours_do_not_run_together() {
    for html in [
        "<form>a</form><form>b</form>",
        "<details><summary>a</summary>b</details>",
        "<fieldset><legend>a</legend>b</fieldset>",
    ] {
        assert_eq!(blocks(html), [text("a"), text("b")], "{html}");
    }
}

#[test]
fn breaks_that_a_style_keeps_are_shown() {
    let html = "<div style='white-space:pre-wrap'>one\ntwo\n\nthree</div>";
    assert_eq!(blocks(html), [text("one\ntwo\n\nthree")]);
}
