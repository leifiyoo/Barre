use super::*;
use crate::{Address, Draft, ParseOptions, build_with_logo, parse};

/// A PNG of 480 by 80 pixels.
fn picture() -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    let white = image::RgbImage::new(480, 80);
    white.write_to(&mut bytes, ImageFormat::Png).unwrap();
    bytes.into_inner()
}

#[test]
fn html_code_reads_as_text_in_the_composer() {
    let written = "<div><b>Mia Berger</b><br>\n  <a href=\"https://x.example\">x.example</a></div>\n\
                   <table><tr><td>A &amp; B</td><td>&lt;3</td></tr></table>";
    assert_eq!(
        signature_text(written, false),
        "Mia Berger\nx.example\nA & B <3"
    );
    assert_eq!(signature_text("Mia  \n", false), "Mia");
    assert_eq!(signature_text("<3 Mia", false), "<3 Mia");
    assert_eq!(
        signature_text("<p><img src=\"https://x.example/a.png\"></p>", false),
        ""
    );
    assert_eq!(signature_text("", true), "--");
}

#[test]
fn nothing_that_runs_goes_out() {
    let written = "<div onclick=\"x()\" style=\"color:red\"><script>x()</script>\
                   <a href=\"javascript:x()\">go</a><img src=\"data:image/png;base64,AA\">\
                   <iframe src=\"https://x.example\"></iframe><form><input></form>Mia</div>";
    let text = format!("Hi\n\n{}", signature_text(written, false));
    let html = signed_html(&text, written, None).unwrap_or_default();
    for bad in ["onclick", "script", "data:", "iframe", "<form", "<input"] {
        assert!(!html.contains(bad), "{bad} in {html}");
    }
    assert!(html.contains("style=\"color:red\""), "{html}");
}

#[test]
fn the_signature_is_replaced_where_the_user_left_it() {
    let written = "<b>Mia</b>";
    let text = "Hi\n\nMia\n\nOn Monday, Bo wrote:\n> Mia";
    let html = signed_html(text, written, None).unwrap_or_default();
    assert_eq!(html.matches("<b>Mia</b>").count(), 1, "{html}");
    assert!(html.contains("<blockquote><div>Mia</div></blockquote>"));
    // A changed or removed signature stays as it was written.
    assert_eq!(signed_html("Hi\n\nMiaa", written, None), None);
    assert_eq!(signed_html("Hi\n> Mia", written, None), None);
    assert_eq!(signed_html("Hi\n\nMia", "Mia", None), None);
    assert!(signed_html("Hi", "", None).is_none());
}

#[test]
fn only_small_pictures_are_a_logo() {
    assert_eq!(logo(&picture()).map(|logo| logo.width), Some(240));
    assert!(logo(b"<svg></svg>").is_none());
    assert!(logo(b"\x89PNG\r\n\x1a\nbroken").is_none());
    assert!(logo(&vec![0; LARGEST_LOGO + 1]).is_none());
}

#[test]
fn a_chosen_width_stays_within_the_picture() {
    let Some(logo) = logo(&picture()) else {
        panic!("no logo");
    };
    let (least, most) = logo.widths();
    assert_eq!(logo.width_for(None), logo.width);
    assert_eq!(logo.width_for(Some(100)), 100);
    assert_eq!(logo.width_for(Some(1)), least);
    assert_eq!(logo.width_for(Some(u32::MAX)), most);
    assert!(most <= logo.natural.0.min(WIDEST_LOGO));
}

#[test]
fn a_logo_travels_in_the_mail_and_is_no_attachment() {
    let Some(logo) = logo(&picture()) else {
        panic!("no logo");
    };
    let person = |email: &str| Address {
        name: None,
        email: email.into(),
    };
    let mut draft = Draft {
        from: person("mia@example.com"),
        to: vec![person("bo@example.com")],
        text: "Hi\n\n--".into(),
        html: signed_html("Hi\n\n--", "", Some(logo.width)),
        ..Draft::default()
    };
    for files in [0, 1] {
        if files == 1 {
            draft.files.push(DraftFile {
                name: "a.txt".into(),
                mime: "text/plain".into(),
                bytes: b"a".to_vec(),
            });
        }
        let raw = build_with_logo(&draft, Some(&logo.file)).unwrap();
        let source = String::from_utf8_lossy(&raw);
        assert!(source.contains("multipart/related"), "{source}");
        assert!(source.contains("Content-ID: <logo>"), "{source}");
        let mail = parse(&raw, &ParseOptions::default()).unwrap();
        assert_eq!(mail.text.trim(), "Hi\n\n--");
        assert_eq!(mail.attachments.len(), files, "{:?}", mail.attachments);
    }
}

#[test]
fn a_long_animation_is_too_much_to_draw() {
    use image::codecs::gif::GifEncoder;
    let mut bytes = Vec::new();
    let mut gif = GifEncoder::new(&mut bytes);
    for _ in 0..5 {
        gif.encode_frame(image::Frame::new(image::RgbaImage::new(10, 10)))
            .unwrap();
    }
    drop(gif);
    let logo = logo(&bytes).unwrap();
    assert!(logo.draws_within(500));
    assert!(!logo.draws_within(499));
    assert!(!logo.draws_within(99));
}
