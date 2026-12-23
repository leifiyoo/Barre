use barre_core::mime::{Block, LinkWarning, Risk, Span, Verdict};

use super::fixtures::{Mail, link, mail, p, person};
use super::mails::{DAY, HOUR};

/// Messages that tend to break a mail client.
pub fn tricky(now: i64) -> Vec<Mail> {
    let mut phishing = mail(
        person("Parcel Service", "parcel-alerts"),
        "Your parcel is on hold",
        now - 5 * HOUR,
        vec![
            p("We could not deliver your parcel. Pay the customs fee of €1.99 to release it."),
            Block::Paragraph(vec![
                link(
                    "www.parcel.example.com",
                    "198.51.100.23",
                    Some(LinkWarning::IpAddress),
                ),
                Span::plain(" or "),
                link(
                    "parcel.example.com/pay",
                    "pay.example.net",
                    Some(LinkWarning::TextNamesOtherHost),
                ),
            ]),
        ],
    )
    .unread()
    .stranger()
    .file(
        "label.pdf.exe",
        "application/x-msdownload",
        412_672,
        Risk::Executable,
    );
    phishing.message.headers.auth.dkim = Verdict::Fail;
    phishing.message.headers.auth.dmarc = Verdict::Fail;

    let long = "Notes from the planning meeting about the spring catalogue, the new shelves and \
                the question of who feeds the cat while everybody is away at the book fair"
        .repeat(3);
    vec![
        phishing,
        mail(
            person("ליאור כהן", "lior"),
            "שלום רובין, מה שלומך? 🌿",
            now - 2 * DAY,
            vec![
                p("שלום רובין, התמונות מהטיול מוכנות. אשלח לך קישור מחר."),
                p("Emoji too: 👩🏽‍🌾 🏳️‍🌈 👨‍👩‍👧‍👦 🇩🇪"),
            ],
        ),
        mail(
            person(
                "Dr. Maximiliane von Hohenstein-Rademacher zu Altenburg",
                "mx",
            ),
            &long,
            now - 3 * DAY,
            vec![
                p(&long),
                Block::Code("cargo run -p barre -- --demo --theme dark".into()),
            ],
        ),
    ]
}
