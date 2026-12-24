use barre_core::mime::{
    Address, Attachment, AuthResults, Block, Headers, ImageRef, Link, LinkWarning, Message, Risk,
    Span, Verdict,
};
use barre_core::protocol::{Account, AccountId, AccountState, Folder, FolderId, KeepOffline, Role};

/// One invented message and where it is.
#[derive(Clone)]
pub struct Mail {
    pub folder: FolderId,
    pub message: Message,
    pub unread: bool,
    pub flagged: bool,
    pub count: u32,
    pub known_sender: bool,
}

pub const ICLOUD: AccountId = AccountId(1);
pub const GMAIL: AccountId = AccountId(2);

pub fn accounts() -> Vec<Account> {
    [
        (ICLOUD, "iCloud", "me@example.com"),
        (GMAIL, "Gmail", "studio@example.com"),
    ]
    .map(|(id, name, address)| Account {
        id,
        address: address.into(),
        name: name.into(),
        sender_name: "Robin Hale".into(),
        signature: "Robin".into(),
        aliases: Vec::new(),
        keep_offline: KeepOffline::Year,
        only_here: 0,
        service: None,
        notify: true,
        state: AccountState::Ready,
    })
    .into()
}

/// Folder ids are the account id times 10 plus the place in this list.
pub fn folders(account: AccountId) -> Vec<Folder> {
    let roles = [
        ("Inbox", Some(Role::Inbox)),
        ("Drafts", Some(Role::Drafts)),
        ("Sent", Some(Role::Sent)),
        ("Archive", Some(Role::Archive)),
        ("Spam", Some(Role::Spam)),
        ("Trash", Some(Role::Trash)),
        ("Travel", None),
    ];
    (0..)
        .zip(roles)
        .map(|(place, (name, role))| Folder {
            id: FolderId(account.0 * 10 + place),
            name: name.into(),
            role,
            unread: 0,
        })
        .collect()
}

/// The folder of `account` with this role.
pub fn folder(account: AccountId, role: Role) -> FolderId {
    folders(account)
        .iter()
        .find(|folder| folder.role == Some(role))
        .map_or(FolderId(account.0 * 10), |folder| folder.id)
}

pub fn person(name: &str, email: &str) -> Address {
    Address {
        name: Some(name.into()),
        email: format!("{email}@example.com"),
    }
}

/// A read message from a known sender in the iCloud inbox. The fixtures change
/// what differs.
pub fn mail(from: Address, subject: &str, date: i64, body: Vec<Block>) -> Mail {
    Mail {
        folder: folder(ICLOUD, Role::Inbox),
        message: Message {
            headers: Headers {
                from: vec![from],
                to: vec![person("Robin Hale", "me")],
                subject: subject.into(),
                date: Some(date),
                message_id: Some(format!("{date}@example.com")),
                auth: AuthResults {
                    spf: Verdict::Pass,
                    dkim: Verdict::Pass,
                    dmarc: Verdict::Pass,
                },
                ..Headers::default()
            },
            text: plain_text(&body),
            body,
            attachments: Vec::new(),
        },
        unread: false,
        flagged: false,
        count: 1,
        known_sender: true,
    }
}

impl Mail {
    pub fn unread(mut self) -> Self {
        self.unread = true;
        self
    }
    pub fn flagged(mut self) -> Self {
        self.flagged = true;
        self
    }
    pub fn count(mut self, count: u32) -> Self {
        self.count = count;
        self
    }
    pub fn stranger(mut self) -> Self {
        self.known_sender = false;
        self
    }
    pub fn at(mut self, account: AccountId, role: Role) -> Self {
        self.folder = folder(account, role);
        self
    }
    pub fn file(mut self, name: &str, mime: &str, size: u64, risk: Risk) -> Self {
        let part = u32::try_from(self.message.attachments.len()).unwrap_or(0) + 2;
        self.message.attachments.push(Attachment {
            part,
            name: name.into(),
            mime: mime.into(),
            size,
            risk,
        });
        self
    }
}

pub fn p(text: &str) -> Block {
    Block::Paragraph(vec![Span::plain(text)])
}

pub fn bold(text: &str) -> Span {
    Span {
        bold: true,
        ..Span::plain(text)
    }
}

pub fn link(text: &str, host: &str, warning: Option<LinkWarning>) -> Span {
    Span {
        link: Some(Link {
            url: format!("https://{host}/"),
            host: host.into(),
            warning,
        }),
        ..Span::plain(text)
    }
}

pub fn remote_image(name: &str, alt: &str) -> Block {
    Block::Image(ImageRef::Remote {
        url: format!("https://news.example.com/{name}.png"),
        alt: alt.into(),
    })
}

/// The words of the blocks, one block per line.
pub fn plain_text(blocks: &[Block]) -> String {
    let mut lines = Vec::new();
    for block in blocks {
        match block {
            Block::Paragraph(spans) | Block::Heading(_, spans) => {
                lines.push(spans.iter().map(|span| span.text.as_str()).collect());
            }
            Block::Quote(inner) => lines.push(plain_text(inner)),
            Block::List { items, .. } => lines.extend(items.iter().map(|item| plain_text(item))),
            Block::Table(rows) => lines.extend(rows.iter().map(|row| {
                let cells: Vec<_> = row.iter().map(|cell| plain_text(cell)).collect();
                cells.join(" ")
            })),
            Block::Code(text) => lines.push(text.clone()),
            Block::Image(_) | Block::Rule => {}
        }
    }
    lines.join("\n")
}
