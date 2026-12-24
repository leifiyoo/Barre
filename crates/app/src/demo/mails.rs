use barre_core::mime::{Block, Risk, Span, Unsubscribe};
use barre_core::protocol::Role;

use super::fixtures::{GMAIL, ICLOUD, Mail, bold, link, mail, p, person, remote_image};

use super::tricky::tricky;

const MINUTE: i64 = 60;
pub(super) const HOUR: i64 = 60 * MINUTE;
pub(super) const DAY: i64 = 24 * HOUR;

/// All invented messages, dated back from `now`.
pub fn mails(now: i64) -> Vec<Mail> {
    let mut all = recent(now);
    all.extend(tricky(now));
    all.extend(older(now));
    all.extend(elsewhere(now));
    all
}

fn recent(now: i64) -> Vec<Mail> {
    let mia = || person("Mia Berger", "mia");
    vec![
        mail(
            mia(),
            "Studio visit on Thursday",
            now - 12 * MINUTE,
            vec![
                p("Hi Robin,"),
                p(
                    "I will bring the paper samples to the studio on Thursday. The heavier stock \
                   arrived this morning and it takes ink much better than the last batch.",
                ),
                p("Two things to decide while we are there:"),
                Block::List {
                    ordered: true,
                    items: vec![
                        vec![p("Which of the three greens we print.")],
                        vec![p("Whether the cover gets a fold or stays flat.")],
                    ],
                },
                p("Does ten o'clock still work for you?"),
                p("Mia"),
                Block::Quote(vec![p(
                    "Thursday is good. Could you bring the samples we talked about?",
                )]),
            ],
        )
        .unread()
        .file("samples.pdf", "application/pdf", 245_760, Risk::Normal)
        .file("greens.png", "image/png", 1_887_436, Risk::Normal),
        mail(
            person("Jonas Weiss", "jonas"),
            "Invoice 2041",
            now - 44 * MINUTE,
            vec![
                p("Hello Robin,"),
                p("here is the invoice for November. It is due in 14 days."),
                Block::Table(
                    [
                        ["Item", "Hours", "Amount"],
                        ["Layout", "12", "€960.00"],
                        ["Proofreading", "4", "€280.00"],
                        ["Total", "16", "€1,240.00"],
                    ]
                    .map(|row| row.map(|cell| vec![p(cell)]).into())
                    .into(),
                ),
                p("Thank you for the good work together."),
                p("Jonas"),
            ],
        )
        .unread()
        .file("invoice-2041.pdf", "application/pdf", 88_064, Risk::Normal),
        newsletter(now - 2 * HOUR),
        mail(
            person("Ada Novak", "ada"),
            "Train tickets",
            now - DAY - 3 * HOUR,
            vec![
                p("The tickets are booked. We leave at 8:14 from platform 6 and change once."),
                p("I put us in the quiet car."),
            ],
        )
        .flagged(),
    ]
}

fn newsletter(date: i64) -> Mail {
    let mut mail = mail(
        person("Field Notes Weekly", "news"),
        "Five gardens worth a detour this winter",
        date,
        vec![
            remote_image("header", "A garden under snow"),
            Block::Heading(1, vec![Span::plain("Five gardens worth a detour")]),
            p("Most gardens close for the season. These five are better in the cold."),
            Block::Heading(2, vec![Span::plain("1. The walled garden")]),
            Block::Paragraph(vec![
                Span::plain("Open every day until four. "),
                link("Read the full guide", "news.example.com", None),
                Span::plain(" or "),
                link("plan your route", "maps.example.com", None),
                Span::plain("."),
            ]),
            remote_image("wall", "An old brick wall with roses"),
            Block::Rule,
            p("You get this letter because you signed up on our site."),
        ],
    )
    .unread()
    .stranger()
    .at(GMAIL, Role::Inbox);
    mail.message.headers.unsubscribe = Some(Unsubscribe::OneClick(
        "https://news.example.com/unsubscribe".into(),
    ));
    mail
}

fn older(now: i64) -> Vec<Mail> {
    let list = [
        (
            "Theo Lindqvist",
            "theo",
            "Keys for the cabin",
            "They are with the neighbour, second door on the left.",
            4,
        ),
        (
            "Noor Haddad",
            "noor",
            "Photos from Saturday",
            "Forty of them, most are even sharp.",
            6,
        ),
        (
            "City Library",
            "library",
            "Two books are due on Friday",
            "You can extend them once for two more weeks.",
            9,
        ),
        (
            "Ida Sorensen",
            "ida",
            "Recipe",
            "Less sugar than it says, and ten minutes longer.",
            13,
        ),
        (
            "Samir Patel",
            "samir",
            "Draft of chapter two",
            "The middle part still drags. Be honest.",
            21,
        ),
        (
            "Lena Vogt",
            "lena",
            "Choir on Tuesday",
            "We meet half an hour earlier this time.",
            34,
        ),
        (
            "Marco Bellini",
            "marco",
            "Bike is ready",
            "New chain and brake pads. You can pick it up any day before six.",
            58,
        ),
        (
            "Yuki Tanaka",
            "yuki",
            "Address in Kyoto",
            "The house is behind the bakery, look for the blue gate.",
            120,
        ),
        (
            "Elif Demir",
            "elif",
            "Flat keys",
            "Handed over, everything signed.",
            240,
        ),
        (
            "Pavel Horak",
            "pavel",
            "Concert next year",
            "They added a second date.",
            420,
        ),
    ];
    list.into_iter()
        .map(|(name, address, subject, text, days)| {
            mail(
                person(name, address),
                subject,
                now - days * DAY,
                vec![p(text)],
            )
        })
        .collect()
}

fn elsewhere(now: i64) -> Vec<Mail> {
    let me = || person("Robin Hale", "me");
    let mut sent = mail(
        me(),
        "Re: Studio visit on Thursday",
        now - 3 * HOUR,
        vec![Block::Paragraph(vec![
            Span::plain("Thursday is good. Could you bring "),
            bold("the samples"),
            Span::plain(" we talked about?"),
        ])],
    )
    .at(ICLOUD, Role::Sent);
    sent.message.headers.to = vec![person("Mia Berger", "mia")];
    vec![
        sent,
        mail(
            me(),
            "Packing list",
            now - 2 * DAY,
            vec![p("Boots, map, thermos.")],
        )
        .at(ICLOUD, Role::Drafts),
        mail(
            person("Ada Novak", "ada"),
            "Hotel confirmed",
            now - 8 * DAY,
            vec![p("Two nights, breakfast included.")],
        )
        .at(ICLOUD, Role::Archive),
        mail(
            person("Ada Novak", "ada"),
            "Train tickets",
            now - 6 * DAY,
            vec![p("Window or aisle? I would book tonight.")],
        )
        .at(ICLOUD, Role::Archive),
        mail(
            person("Mia Berger", "mia"),
            "Studio visit on Thursday",
            now - 5 * HOUR,
            vec![p("Shall we meet at the studio on Thursday?")],
        ),
        mail(
            person("Prize Office", "prize"),
            "You have been selected",
            now - DAY,
            vec![p("Claim within 24 hours.")],
        )
        .stranger()
        .at(GMAIL, Role::Spam),
        mail(
            person("Nils Brandt", "nils"),
            "Poster for the reading",
            now - 7 * HOUR,
            vec![p(
                "Can you send me the final size? The printer needs it today.",
            )],
        )
        .unread()
        .at(GMAIL, Role::Inbox),
    ]
}

/// `count` short messages, for checking the speed of the list.
pub fn many(now: i64, count: i64) -> Vec<Mail> {
    (0..count)
        .map(|number| {
            let body = vec![p("One of very many messages.")];
            mail(
                person("Mia Berger", "mia"),
                &format!("Message {number}"),
                now - number * MINUTE,
                body,
            )
        })
        .collect()
}
