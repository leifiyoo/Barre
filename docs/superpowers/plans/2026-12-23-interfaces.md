# Shared interfaces

Names and signatures that more than one milestone uses. Change them here first.

## Verified library facts (2026-12-23)

Checked on Windows with throwaway builds and the library sources. Use Rust
1.100.1.

| Fact | Consequence |
| --- | --- |
| `gpui` 0.3.0 does not build on Rust 1.99 | pin the toolchain first |
| `gpui-component` 1.1.0 and `gpui` 0.3.0 resolve to one `gpui` and open a window | use both |
| `open_window` returns a `Task` | await it to see the error |
| `gpui-component` ships sidebar, settings, command palette, dialog and input | theme them, do not rebuild them |
| GPUI's default HTTP client refuses every request | never set one |
| An `ImageSource` made from a path reads that file | never build a path or image URL from mail |
| SQLCipher builds with Strawberry Perl; FTS5 works; first build takes about 7 minutes | `OPENSSL_SRC_PERL` must point to it, cache it in CI |
| SQLCipher prints to stderr on a wrong key | `PRAGMA cipher_log_level = NONE` before the key |
| `async-imap` 0.12 parses Gmail's message and thread ids | group by the thread id on Gmail, by `References` elsewhere |
| `lettre` 0.11 has `Mechanism::Xoauth2` | one SMTP path for passwords and OAuth |
| `rustls` builds with `aws-lc-rs` without extra tools | use it everywhere, `lettre` feature `aws-lc-rs`, no `ring` |
| `keyring` 4.2 has `v1::Entry::{new, set_secret, get_secret, delete_credential}` | used by `SystemSecrets` |
| `rappct` 0.13.3 cannot start a process without capabilities | own launch code in `barre-platform` |
| No known vulnerabilities; 7 unmaintained notices, all on indirect libraries | `deny.toml` checks maintenance for direct ones |

## `barre-mime`

```rust
pub struct Address { pub name: Option<String>, pub email: String }
pub struct Headers {
    pub message_id: Option<String>, pub in_reply_to: Option<String>,
    pub references: Vec<String>, pub from: Vec<Address>, pub to: Vec<Address>,
    pub cc: Vec<Address>, pub bcc: Vec<Address>, pub reply_to: Vec<Address>, pub subject: String,
    pub date: Option<i64>, pub unsubscribe: Option<Unsubscribe>,
    pub auth: AuthResults,
}
pub enum Unsubscribe { OneClick(String), Mail { to: String, subject: String }, Page(String) }
pub struct AuthResults { pub spf: Verdict, pub dkim: Verdict, pub dmarc: Verdict }
pub enum Verdict { Pass, Fail, Unknown }
pub enum Block {
    Paragraph(Vec<Span>), Heading(u8, Vec<Span>),
    List { ordered: bool, items: Vec<Vec<Block>> }, Quote(Vec<Block>),
    Code(String), Image(ImageRef), Table(Vec<Vec<Vec<Block>>>), Rule,
}
pub struct Span {
    pub text: String, pub bold: bool, pub italic: bool, pub underline: bool,
    pub strike: bool, pub code: bool, pub link: Option<Link>,
}
pub struct Link { pub url: String, pub host: String, pub warning: Option<LinkWarning> }
pub enum LinkWarning { TextNamesOtherHost, LookAlike, IpAddress }
pub enum ImageRef { Inline { part: u32 }, Remote { url: String, alt: String } }
pub struct Attachment { pub part: u32, pub name: String, pub mime: String, pub size: u64, pub risk: Risk }
pub enum Risk { Normal, Executable }
pub struct Message {
    pub headers: Headers, pub body: Vec<Block>, pub text: String,
    pub attachments: Vec<Attachment>,
}
pub struct Bitmap { pub width: u32, pub height: u32, pub rgba: Vec<u8> }
pub struct Draft {
    pub from: Address, pub to: Vec<Address>, pub cc: Vec<Address>,
    pub bcc: Vec<Address>, pub subject: String, pub text: String,
    pub html: Option<String>, pub in_reply_to: Option<String>,
    pub references: Vec<String>, pub files: Vec<DraftFile>,
}
pub struct DraftFile { pub name: String, pub mime: String, pub bytes: Vec<u8> }

pub struct ParseOptions { pub trusted_authserv: Vec<String>, pub strip_tracking: bool }
pub fn parse(raw: &[u8], options: &ParseOptions) -> Result<Message, ParseError>;
pub fn attachment(raw: &[u8], part: u32) -> Result<Vec<u8>, ParseError>;
pub fn decode_image(bytes: &[u8]) -> Result<Bitmap, ImageError>;
pub fn build(draft: &Draft) -> Result<Vec<u8>, BuildError>;
pub fn mailbox(address: &Address) -> Result<String, BuildError>; // checked, for the envelope
pub fn to_html(text: &str) -> Option<String>; // `None` without marks
```

## `barre-net`

```rust
pub struct Server { pub host: String, pub port: u16, pub security: Security, pub pinned: Option<[u8; 32]> }
pub enum Security { Tls, StartTls }
pub enum Login { Password { user: String, password: SecretString }, OAuth { user: String, token: SecretString } }
pub enum NetError {
    Unreachable, Busy, BadCertificate { fingerprint: [u8; 32] }, CertificateChanged { fingerprint: [u8; 32] },
    NoEncryption, SignInRejected, SignInExpired, Protocol, TooLarge, Timeout,
    Refused(String), MailboxFull(String), Gone,
}
pub enum UidRange { From(u32), List(Vec<u32>) }
pub struct Flags { pub seen: bool, pub flagged: bool, pub answered: bool, pub draft: bool, pub deleted: bool }

pub trait MailSession: Send {
    async fn folders(&mut self) -> Result<Vec<RemoteFolder>, NetError>;
    async fn select(&mut self, path: &str) -> Result<FolderState, NetError>;
    async fn uids(&mut self) -> Result<Vec<u32>, NetError>;
    async fn headers(&mut self, uids: UidRange) -> Result<Vec<RemoteHeader>, NetError>;
    async fn flags(&mut self, uids: UidRange, changed_since: Option<u64>) -> Result<Vec<(u32, Flags)>, NetError>;
    async fn body_part(&mut self, uid: u32, start: u32, length: u32) -> Result<BodyPart, NetError>;
    async fn set_flags(&mut self, uids: &[u32], flags: Flags, on: bool) -> Result<(), NetError>;
    async fn move_to(&mut self, uids: &[u32], path: &str) -> Result<(), NetError>;
    async fn expunge(&mut self, uids: &[u32]) -> Result<(), NetError>;
    async fn append(&mut self, path: &str, raw: &[u8], flags: Flags) -> Result<(), NetError>;
    async fn idle(&mut self, timeout: Duration) -> Result<IdleEvent, NetError>;
    async fn search(&mut self, text: &str) -> Result<Vec<u32>, NetError>;
}
pub struct BodyPart { pub bytes: Vec<u8>, pub last: bool }
pub struct RemoteFolder { pub path: String, pub name: String, pub role: Option<Role> }
pub struct FolderState { pub uid_validity: u32, pub uid_next: u32, pub highest_modseq: Option<u64>, pub exists: u32 }
pub struct RemoteHeader {
    pub uid: u32, pub flags: Flags, pub size: u32, pub received: i64,
    pub raw: Vec<u8>, pub gmail_id: Option<u64>, pub gmail_thread: Option<u64>,
}
pub enum IdleEvent { Changed, TimedOut }

pub async fn connect(server: &Server, login: &Login) -> Result<ImapSession, NetError>;
// `begin` runs before the server gets the text. False stops it.
pub async fn send(server: &Server, login: &Login, from: &str, to: &[String], raw: &[u8], begin: impl Future<Output = bool>) -> Result<(), SendError>;
pub fn discover(domain: &str, http: &dyn Http) -> Option<Discovered>;
pub async fn authorize(provider: &OAuthProvider, address: &str, open: impl FnOnce(String)) -> Result<Tokens, OAuthError>;
pub async fn refresh(provider: &OAuthProvider, refresh: &SecretString) -> Result<Tokens, OAuthError>;
pub async fn revoke(provider: &OAuthProvider, refresh: &SecretString) -> Result<(), OAuthError>;
```

## `barre-core`

```rust
pub struct AccountId(pub i64);
pub struct FolderId(pub i64);
pub struct MessageId(pub i64);
pub enum Role { Inbox, Sent, Drafts, Archive, Trash, Spam, All, Flagged }
pub struct Account {
    pub id: AccountId, pub address: String, pub name: String, pub sender_name: String,
    pub signature: String, pub aliases: Vec<String>, pub keep_offline: KeepOffline,
    pub notify: bool, pub only_here: u32, pub state: AccountState,
}
pub enum KeepOffline { Month, Year, Everything }
pub enum AccountState {
    Ready, FirstSync, SignInExpired, MailboxFull(String),
    CertificateChanged { host: String, port: u16, old: [u8; 32], new: [u8; 32] },
}
pub struct Folder { pub id: FolderId, pub name: String, pub role: Option<Role>, pub unread: u32 }
pub struct NewAccount { pub address: String, pub login: NewLogin, pub servers: Option<Servers>, pub pins: Vec<PinnedCertificate> }
pub enum NewLogin { Password(SecretString), Browser(Service) }
pub struct Servers { pub imap: ServerAddress, pub smtp: ServerAddress }
pub struct ServerAddress { pub host: String, pub port: u16, pub start_tls: bool, pub user: Option<String> }
pub enum Notice {
    Offline, Online, Sent(Option<Ticket>),
    NotSent { ticket: Ticket, reason: String }, TakenBack(Ticket),
    Saved(Ticket), NotSaved { ticket: Ticket, reason: String }, NotAdded(NotAdded),
    UnlockFailed { wait: u64, checked: bool }, CannotUnlock(String),
    Error(String),
}
pub enum NotAdded { Reason(String), Certificate(PinnedCertificate) }
pub enum View { AllInboxes, Flagged, AllSent, Outbox, Folder(FolderId), Search(String) }
pub enum Flag { Seen, Flagged, Answered }
pub struct Row {
    pub id: MessageId, pub from: String, pub address: String, pub subject: String,
    pub preview: String, pub date: i64, pub unread: bool, pub flagged: bool,
    pub attachments: bool, pub count: u32,
}
pub enum Command {
    Show(View), Open(MessageId), LoadImages(MessageId),
    Set { ids: Vec<MessageId>, flag: Flag, on: bool },
    Move { ids: Vec<MessageId>, to: FolderId }, Archive(Vec<MessageId>),
    Delete(Vec<MessageId>), Spam(Vec<MessageId>), Undo,
    Send(Ticket, Outgoing), SaveDraft(Outgoing), SaveAttachment { id: MessageId, part: u32, to: PathBuf },
    Retry(MessageId), Unsubscribe(MessageId),
    AddAccount(NewAccount), StopAdding, UpdateAccount(Account), RemoveAccount(AccountId),
    Sync(AccountId), SetSettings(Settings), Lock, Unlock(SecretString), DeleteAllData,
    SignIn(AccountId, NewLogin), SignOut(AccountId), SetPassphrase(Option<SecretString>),
    Block(String), Trust(String), SearchServer(String), Find(String), Suggest(String),
    TrustCertificate(AccountId, [u8; 32]),
}
pub enum Event {
    Accounts(Vec<Account>), Folders(AccountId, Vec<Folder>), Rows(View, Vec<Row>), Found(String, Vec<Row>),
    Suggested(String, Vec<Address>), Failures(Vec<(MessageId, String)>),
    Opened(MessageId, Box<Opened>), Image(MessageId, String, Arc<Bitmap>),
    NewMail(Vec<Row>), Undoable { what: String, sent: Option<Ticket> }, Settings(Settings), Locked, Unlocked,
    Notice(Notice),
}
pub struct Opened { pub account: AccountId, pub message: Message, pub known_sender: bool, pub images_allowed: bool }
pub trait Engine: Send + Sync {
    fn send(&self, command: Command);
    fn events(&self) -> Receiver<Event>;
    fn finish(&self) {} // does what was asked for, before Barre ends
}
pub struct Outgoing {
    pub draft: Draft, pub parts: Vec<(MessageId, u32)>, pub replaces: Option<MessageId>,
    pub writing: Option<Ticket>, // the composer, so that each save replaces the one before
}
```

`Settings` has one field per row in `docs/design.md`, with those defaults.
The string of `Event::Image` is the picture's URL, or `part:<n>` for one inside
the mail. The app marks a message read with `Set` after the delay the user chose;
`Open` alone changes nothing.
Per-account rows live in `Account` and change through `UpdateAccount`.

`Receiver` is `async_channel::Receiver`, so the UI can await it. `SecretString`
is from `secrecy`. `Role` moves to `barre-core`; `barre-net` gets its own type
or `core` converts. `barre-core` re-exports the `barre-mime` types.

## `barre-core::sandbox`

```rust
pub struct Worker { /* the program and the time limit */ }
impl Worker {
    pub fn new(exe: PathBuf) -> Self;
    pub fn parse(&self, raw: Vec<u8>, options: ParseOptions) -> Result<Message, WorkerError>;
    pub fn attachment(&self, raw: Vec<u8>, part: u32) -> Result<Vec<u8>, WorkerError>;
    pub fn image(&self, bytes: Vec<u8>) -> Result<Bitmap, WorkerError>;
}
pub enum WorkerError { Start(String), Crashed, TooSlow, TooLarge, Parse(ParseError), Image(ImageError) }
```

Each call starts a new process. The calls block, so they never run on the UI
thread.

`trait Reader: Send + Sync` has the same three calls. `Worker` implements it, and
sync tests use one without a process.

## `barre-core::store`, `sync` and `engine`

```rust
impl Store {
    pub fn open_with_keyring(path: &Path, secrets: &dyn SecretStore) -> Result<(Store, DbKey), StoreError>;
}
impl MailFiles {
    pub fn new(folder: PathBuf, key: &DbKey) -> Result<MailFiles, StoreError>;
    pub fn write(&self, id: MessageId, raw: &[u8]) -> Result<(), StoreError>;
    pub fn read(&self, id: MessageId) -> Result<Option<Vec<u8>>, StoreError>;
}
pub enum SyncError { Net(NetError), Store(StoreError), Worker, Stopped }
impl Vault { // the store, the files and the reader of one or more accounts
    pub fn new(store: Store, files: MailFiles, reader: Arc<dyn Reader>) -> Vault;
    pub async fn run<T>(..) -> Result<T, SyncError>; // blocking work off the async threads
}
pub enum Job { Fetch(MessageId, oneshot::Sender<()>), SyncNow, Push }
impl<S: MailSession> Mailbox<S> { // one account on one connection
    pub fn new(session: S, account: AccountId, vault: Arc<Vault>, jobs: Receiver<Job>) -> Mailbox<S>;
    pub async fn sync_all(&mut self, progress: Progress<'_>) -> Result<Changes, SyncError>;
    pub async fn sync_inbox(&mut self, progress: Progress<'_>) -> Result<Changes, SyncError>;
    pub async fn serve(&mut self, job: Job) -> Result<bool, SyncError>;
}
pub struct Places { pub data: PathBuf, pub worker: PathBuf }
impl MailEngine { // implements Engine
    pub fn start(places: Places, secrets: Arc<dyn SecretStore>) -> io::Result<MailEngine>;
}
```

`log::note` writes one line to the log. Pass it no address, no mail and no text
from a server. `log::describe` turns a `SyncError` into a line that is safe.

`barre-app` knows only `barre-core`. Demo mode is a second `Engine`.
