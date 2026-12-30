use super::*;
use crate::{ParseOptions, parse};

fn mail(text: &str, html: &str) -> String {
    let raw = format!(
        "Content-Type: multipart/alternative; boundary=b\r\n\r\n\
         --b\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n{text}\r\n\
         --b\r\nContent-Type: text/html; charset=utf-8\r\n\r\n{html}\r\n--b--\r\n"
    );
    parse(raw.as_bytes(), &ParseOptions::default())
        .unwrap()
        .excerpt
}

#[test]
fn a_designed_mail_is_told_by_what_it_shows() {
    let html = "<style>p { color: red }</style>\
        <div style=\"display:none\">hidden</div>\
        <a href=\"https://shop.example\"><img src=\"https://shop.example/logo.png\"></a>\
        <img src=\"https://shop.example/a.png\" alt=\"Banner\"><p>Lunch looks good</p>";
    for text in [
        "96 html, body { font-family:Helvetica !important; }",
        "<!DOCTYPE html PUBLIC \"-//W3C//DTD XHTML 1.0 Transitional//EN\">",
        "View image: (https://media.example/a.png)",
    ] {
        assert_eq!(mail(text, html), "Lunch looks good", "{text}");
    }
}

#[test]
fn a_mail_of_pictures_is_told_by_its_text() {
    let html = "<img src=\"https://shop.example/a.png\">";
    assert_eq!(mail("Half price today", html), "Half price today");
    assert_eq!(mail("<html><body></body></html>", html), "");
}

#[test]
fn addresses_and_their_labels_are_left_out() {
    let text = "View image: (https://media.example/cdn-cgi/image/fit=scale-down/a.png)\n\
        Caption\n\nFollow image link: (https://a.example/x)\n\n\
        Read it at https://a.example/x today, or <www.b.example>.\n\
        [image: Logo of B] See [the list](https://a.example/list) now";
    assert_eq!(
        of_text(text),
        "Caption Read it at today, or See [the list now"
    );
}

#[test]
fn drawn_rules_and_blank_letters_are_left_out() {
    let text = "Firecrawl\n--------------------------------\nHey there,\u{200C} \u{200C}\u{34F}\n\
        =====Totals===== 3 --- 4... #news";
    assert_eq!(
        of_text(text),
        "Firecrawl Hey there, Totals 3 --- 4... #news"
    );
}

#[test]
fn style_sheets_are_left_out() {
    for text in [
        "96 html, body { font-family:Helvetica, Arial !important; } table, td,\np { margin: 0 }\nHello",
        "@media screen { .a { width: 1px } }\nHello",
        "Hello\nbody{ fo: 1",
    ] {
        assert_eq!(of_text(text), "Hello", "{text}");
    }
    for text in ["Use {name} here", "Send {\"a\": 1} and } or {"] {
        assert_eq!(of_text(text), text);
    }
}

#[test]
fn html_sent_as_text_is_read_as_html() {
    let text = "<!DOCTYPE html PUBLIC \"-//W3C//DTD XHTML 1.0//EN\">\n\
        <html xmlns=\"http://www.w3.org/1999/xhtml\"><head><style>a {}</style></head>\n\
        <body><p>Or for street food?</p></body></html>";
    assert_eq!(of_text(text), "Or for street food?");
}

#[test]
fn quotes_do_not_show() {
    let html = "<p>Yes</p><p>On 27.12.2026 Mia wrote:</p><blockquote>When?</blockquote>";
    assert_eq!(mail("", html), "Yes");
    assert_eq!(of_text("Yes\n\nOn 27.12.2026 Mia wrote:\n> When?"), "Yes");
}

#[test]
fn a_hostile_text_ends_at_a_limit() {
    for text in [
        "{".repeat(200_000),
        "{a:".repeat(100_000),
        "a,\n{a:}".repeat(20_000),
        "http://".repeat(100_000),
        "x ".repeat(1_000_000),
        "ü".repeat(200_000),
    ] {
        assert!(of_text(&text).chars().count() <= 300);
    }
}

#[test]
fn the_preview_stops_even_when_a_word_ends_exactly_at_the_limit() {
    for length in [MOST_LETTERS - 1, MOST_LETTERS] {
        let start = "ü".repeat(length);
        assert_eq!(of_text(&format!("{start} next paragraph")), start);
    }
}
