//! Answers as the usual mail programs write them.

use barre_core::mime::{Message, ParseOptions, parse};

use super::quoted::quoted_from;

fn mail(html: &str) -> Message {
    let raw = format!("Subject: Re: Visit\r\nContent-Type: text/html; charset=utf-8\r\n\r\n{html}");
    parse(raw.as_bytes(), &ParseOptions::default()).unwrap()
}

fn shown(message: &Message) -> String {
    let at = quoted_from(&message.body).unwrap_or(message.body.len());
    format!("{:?}", message.body.get(..at).unwrap_or_default())
}

#[test]
fn gmail_apple_mail_and_outlook_answers_fold_their_quote() {
    let gmail = r#"<div dir="ltr">Yes, Friday works.</div><br>
        <div class="gmail_quote gmail_quote_container">
        <div dir="ltr" class="gmail_attr">On Tue, 22 Dec 2026 at 10:00, Mia &lt;<a href="mailto:mia@example.com">mia@example.com</a>&gt; wrote:<br></div>
        <blockquote class="gmail_quote" style="margin:0px 0px 0px 0.8ex;border-left:1px solid rgb(204,204,204);padding-left:1ex">
        <div dir="ltr">Old words</div></blockquote></div>"#;
    let apple = r#"<html><head><meta charset="utf-8"></head><body style="word-wrap:break-word">
        <div>Yes, Friday works.</div><div><br><blockquote type="cite">
        <div>On 22 Dec 2026, at 10:00, Mia &lt;mia@example.com&gt; wrote:</div><br>
        <div><div>Old words</div></div></blockquote></div><br></body></html>"#;
    let outlook = r##"<html><head><style>p{margin:0}</style></head><body dir="ltr">
        <div class="elementToProof">Yes, Friday works.</div>
        <div id="appendonsend"></div>
        <hr style="display:inline-block;width:98%" tabindex="-1">
        <div id="divRplyFwdMsg" dir="ltr"><font face="Calibri, sans-serif" color="#000000"><b>From:</b> Mia &lt;mia@example.com&gt;<br>
        <b>Sent:</b> Tuesday, 22 December 2026 10:00<br><b>To:</b> Leif<br><b>Subject:</b> Visit</font><div>&nbsp;</div></div>
        <div><div>Old words</div></div></body></html>"##;
    // A colored mail is drawn as a page. The quote is found there too.
    let colored = gmail.replace(
        r#"<div dir="ltr">Yes"#,
        r#"<div dir="ltr" style="background:#def">Yes"#,
    );
    assert!(mail(&colored).page.is_some());
    for (name, html) in [("colored", colored.as_str())].into_iter().chain([
        ("gmail", gmail),
        ("apple", apple),
        ("outlook", outlook),
    ]) {
        let message = mail(html);
        let shown = shown(&message);
        assert!(shown.contains("Friday works"), "{name}: {shown}");
        assert!(!shown.contains("Old words"), "{name}: {:?}", message.body);
    }
}
