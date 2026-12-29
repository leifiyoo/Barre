use super::*;
use crate::html::sanitize::MOST_TAGS;

fn page(html: &str) -> Option<String> {
    read(html, &HashMap::from([("logo@x".to_owned(), 4)]), false)
}

/// A designed mail with `inner` in it.
fn cleaned(inner: &str) -> String {
    page(&format!("<div style=\"background:#123456\">{inner}</div>")).expect("a page")
}

#[test]
fn the_look_of_a_newsletter_stays() {
    let html = page(
        r##"<html><head><style>.a{color:red}</style></head>
        <body bgcolor="#F3EFE8" style="margin:0" onload="x()">
        <table class="a" width="600" cellpadding="0"><tr><td valign="top" style="padding:8px">Hi</td></tr></table>"##,
    )
    .unwrap();
    for part in [
        r##"<body bgcolor="#F3EFE8" style="margin:0">"##,
        "<style>.a{color:red}</style>",
        r#"cellpadding="0""#,
        r#"class="a""#,
        r#"valign="top""#,
        "padding:8px",
    ] {
        assert!(html.contains(part), "{part} in {html}");
    }
    assert!(!html.contains("onload"));
}

#[test]
fn nothing_that_acts_or_loads_stays() {
    for bad in [
        "<script>alert(1)</script>",
        "<iframe src=\"https://a.example\"></iframe>",
        "<link rel=stylesheet href=\"https://a.example/a.css\">",
        "<meta http-equiv=refresh content=\"0;url=https://a.example\">",
        "<base href=\"https://a.example\">",
        "<object data=\"https://a.example\"></object>",
        "<svg><image href=\"https://a.example\"/></svg>",
        "<video src=\"https://a.example\"></video>",
        "<input name=q><textarea>x</textarea><select><option>1</select>",
        "<img src=x onerror=\"alert(1)\">",
        "<a href=\"javascript:alert(1)\">x</a>",
        "<img src=\"file:///C:/Windows/win.ini\">",
        "<style>@import url(https://a.example/a.css);</style>",
        "<style>@IMPORT 'https://a.example/a.css'",
        "<style>@font-face{font-family:x;src:url(https://a.example/x.woff)}</style>",
    ] {
        let html = cleaned(bad).to_lowercase();
        for word in [
            "<script",
            "<iframe",
            "<link",
            "<meta",
            "<base",
            "<object",
            "<svg",
            "<video",
            "<input",
            "<textarea",
            "<select",
            "onerror",
            "javascript",
            "file:",
            "a.example",
        ] {
            assert!(!html.contains(word), "{word} in {html}");
        }
    }
}

#[test]
fn the_other_rules_of_a_sheet_stay() {
    let html = cleaned("<style>@import 'a';.a{color:red}@font-face{src:x}.b{color:blue}</style>");
    assert!(
        html.contains("<style>.a{color:red}.b{color:blue}</style>"),
        "{html}"
    );
}

#[test]
fn a_sheet_with_thousands_of_fonts_is_cleaned_quickly() {
    let sheet = format!(
        "<style>{}.a{{color:red}}</style>",
        "@font-face{}".repeat(20_000)
    );
    let start = std::time::Instant::now();
    assert_eq!(
        without_foreign_rules(&sheet),
        "<style>.a{color:red}</style>"
    );
    assert!(start.elapsed().as_secs() < 2, "{:?}", start.elapsed());
}

#[test]
fn an_attribute_of_the_body_cannot_leave_it() {
    let html = page("<body bgcolor=red class='\"><script>x</script>'>Hi").unwrap();
    assert!(!html.contains("<script"), "{html}");
}

#[test]
fn pictures_inside_the_mail_go_by_their_number() {
    let html = cleaned("<img src=\"cid:logo@x\"><img src=\"cid:logo%40x\"><img src=\"cid:no\">");
    assert_eq!(html.matches("src=\"part:4\"").count(), 2, "{html}");
    assert!(!html.contains("cid:"));
}

#[test]
fn letters_between_people_stay_text() {
    for letter in [
        "<p>Hello</p>",
        "<body bgcolor=white><div style=\"background-color: rgb(255, 255, 255)\">Hi</div>",
        "<div style=\"background:#fff\">Hi</div><div style=\"background-color:#FFFFFF !important\">x</div>",
        "<div style=\"background:none\">Hi</div><td style=\"background:transparent\">x</td>",
        "<div style=\"background:rgba(1,2,3,0)\">Hi</div>",
        "<p>A <span style=\"background:yellow\">marked</span> word</p>",
        "<style>p.MsoNormal{margin:0;font-size:11pt}</style><p class=MsoNormal>Hi</p>",
        "<table><tr><td>One</td></tr></table><img src=\"https://a.example/a.png\">",
        "",
    ] {
        assert_eq!(page(letter), None, "{letter}");
    }
}

#[test]
fn designed_mails_are_found() {
    for mail in [
        "<td bgcolor=\"#EEEEEE\">x</td>".replace("<td", "<table><tr><td"),
        "<body style=\"background-color:#f5f6f8\">x".into(),
        "<style>.card{background:#f5f5f5}</style>x".into(),
        "<div style=\"background:linear-gradient(red,blue)\">x</div>".into(),
        "<table><tr><td><table><tr><td><table><tr><td><img src=\"https://a.example/a.png\"></table></table></table>".into(),
    ] {
        assert!(page(&mail).is_some(), "{mail}");
    }
}

#[test]
fn a_button_makes_a_design() {
    assert!(
        page("<p>Hi <a style=\"background:#000;padding:8px\" href=\"https://a.example\">Go</a>")
            .is_some()
    );
}

/// Receipts and news on white have neither colors nor three tables.
#[test]
fn a_mail_to_a_list_with_a_table_or_a_picture_is_drawn() {
    let bulk = |html| read(html, &HashMap::new(), true);
    assert!(bulk("<table><tr><td>Total: 5</td></tr></table>").is_some());
    assert!(bulk("<p>News</p><img src=\"https://a.example/a.png\">").is_some());
    assert_eq!(bulk("<p>A post to the list</p>"), None);
}

#[test]
fn a_huge_page_is_read_as_text() {
    let start = "<div style=\"background:red\">";
    assert_eq!(page(&format!("{start}{}", "a".repeat(MOST))), None);
    assert_eq!(page(&format!("{start}{}", "<b>".repeat(MOST_TAGS))), None);
}

/// Taking something out of finished HTML could put a tag together.
#[test]
fn nothing_comes_together_from_pieces() {
    let red = "<table bgcolor=red><tr><td>x</td></tr></table>";
    for html in [
        "<style><@import;/style><iframe src=https://a.example></iframe></style>",
        "<style>a{}<@font-face}/style><script>alert(1)</script></style>",
        "src=\"cid:<a href=\"https://a.example/<script>alert(1)</script>\">x</a>",
        "<@import;script>alert(1)</script>",
    ] {
        let page = read(&format!("{red}{html}"), &HashMap::new(), false).unwrap();
        let sheets: Vec<_> = sheets(&page)
            .filter_map(|(from, to)| page.get(from..to))
            .collect();
        let mut rest = page.clone();
        for sheet in sheets {
            rest = rest.replace(sheet, "");
        }
        assert!(
            !rest.contains("<iframe") && !rest.contains("<script"),
            "{page}"
        );
    }
}
