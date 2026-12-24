//! Mails with a design, as shops and newsletters send them. The files are ours, so
//! they are read right here.

use barre_core::mime::{Bitmap, ParseOptions, Unsubscribe, decode_face, decode_image, parse};
use barre_core::protocol::Role;

use super::fixtures::{GMAIL, ICLOUD, Mail, company, mail};
use super::mails::{DAY, HOUR};

/// The user trusts it, so its pictures come at once.
pub const SHOP: &str = "Alder & Pine";
pub const SHOP_ADDRESS: &str = "hello@alder-pine.example";

/// The signs of the companies, by their site.
const SIGNS: [(&str, &[u8]); 4] = [
    (
        "alder-pine.example",
        include_bytes!("../../assets/demo/sign-alder.png"),
    ),
    (
        "fieldnotes.example",
        include_bytes!("../../assets/demo/sign-field.png"),
    ),
    (
        "harbor-roastery.example",
        include_bytes!("../../assets/demo/sign-harbor.png"),
    ),
    (
        "city-library.example",
        include_bytes!("../../assets/demo/sign-library.png"),
    ),
];

pub fn sign(site: &str) -> Option<Bitmap> {
    let (_, file) = SIGNS.iter().find(|(name, _)| *name == site)?;
    decode_face(file).ok()
}

const PICTURES: [(&str, &[u8]); 7] = [
    ("ridge", include_bytes!("../../assets/demo/ridge.png")),
    ("coats", include_bytes!("../../assets/demo/coats.png")),
    ("boots", include_bytes!("../../assets/demo/boots.png")),
    ("knitwear", include_bytes!("../../assets/demo/knitwear.png")),
    ("header", include_bytes!("../../assets/demo/header.png")),
    ("wall", include_bytes!("../../assets/demo/wall.png")),
    ("terrace", include_bytes!("../../assets/demo/terrace.png")),
];

/// All pictures, by the address that the mails give them.
pub fn pictures() -> impl Iterator<Item = (String, Vec<u8>)> {
    let all = PICTURES.iter();
    all.map(|(name, file)| (address(name), file.to_vec()))
}

pub fn picture(url: &str) -> Option<Bitmap> {
    let (_, file) = PICTURES.iter().find(|(name, _)| address(name) == url)?;
    decode_image(file).ok()
}

fn address(name: &str) -> String {
    format!("https://img.example.com/{name}.png")
}

pub fn designs(now: i64) -> Vec<Mail> {
    let mut digest = designed(
        mail(
            company("Field Notes Weekly", "news@fieldnotes.example"),
            "Five gardens worth a detour this winter",
            now - 2 * HOUR,
            Vec::new(),
        ),
        include_str!("../../assets/demo/digest.html"),
    )
    .unread()
    .stranger()
    .at(GMAIL, Role::Inbox);
    digest.message.headers.unsubscribe = Some(Unsubscribe::OneClick(
        "https://news.example.com/unsubscribe".into(),
    ));
    let mut sale = mail(
        company(SHOP, SHOP_ADDRESS),
        "Up to 40% off winter coats",
        now - 5 * HOUR,
        Vec::new(),
    );
    sale.message.headers.unsubscribe = Some(Unsubscribe::OneClick(
        "https://shop.example.com/unsubscribe".into(),
    ));
    let receipt = mail(
        company("Harbor Roastery", "orders@harbor-roastery.example"),
        "Your order 48213 is on its way",
        now - DAY - HOUR,
        Vec::new(),
    );
    vec![
        digest,
        designed(sale, include_str!("../../assets/demo/sale.html")).at(ICLOUD, Role::Inbox),
        designed(receipt, include_str!("../../assets/demo/receipt.html")),
    ]
}

fn designed(mut mail: Mail, html: &str) -> Mail {
    let raw = format!("Content-Type: text/html; charset=utf-8\r\n\r\n{html}");
    let options = ParseOptions {
        strip_tracking: true,
        ..ParseOptions::default()
    };
    if let Ok(read) = parse(raw.as_bytes(), &options) {
        mail.message.page = read.page;
        mail.message.body = read.body;
        mail.message.text = read.text;
    }
    mail
}
