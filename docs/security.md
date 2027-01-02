# Security model

## What we protect

Passwords, tokens, mail content, contacts, and the fact that a mail was opened.

## Who attacks

| Attacker | Tries |
| --- | --- |
| A sender | tracking pixels, phishing links, fake names, malicious HTML, images and attachments |
| Someone on the network | downgrade to plaintext, fake certificates, STARTTLS injection |
| A broken or hostile server | oversized or malformed data |
| Someone with the disk | reading the local mail store |
| Someone at your desk | reading mail on an unlocked computer |
| A bad dependency | code in our build |

Out of scope: malware already running as the signed-in user. It can read what
you can read.

## Linux and macOS

These are newer than Windows. Passwords are in the Secret Service (GNOME Keyring,
KWallet) or the Keychain. Missing there: hiding the window from screen capture,
and on Linux a mark on saved files that says they are from the internet. Idle
time is known on macOS and GNOME only. The screen lock and sleep lock Barre
everywhere it can ask for them.

## Rules

### Network

Barre connects only to:

- your mail servers
- Google or Microsoft sign-in
- while adding an account with a domain that Barre does not know: that domain
  and `autoconfig.thunderbird.net`, also if they redirect. They get the domain,
  not the address.
- GitHub, or the update server of this build: at the start, when the window
  is closed or comes back, when Barre ends and every four hours. On Windows the task
  of the installer also asks every four hours, unless its box was unticked. It learns
  the IP address and that this is Barre, nothing else. It may send Barre on to another
  server, at most 3 times and only over HTTPS. GitHub does that for each file.
  A copy that cannot install an update (a beta, no key, no package) only reads the
  list of releases from `api.github.com`. It takes nothing but the name of a tag
  from it and makes the address of the page itself.
- the sites of companies whose mail is in the list, for logos that do not come
  with Barre, unless you turn logos off. By default only sites from a list of the about 160,000 most linked ones
  and of senders you trust, because a stranger could make a site for a single mail
  to learn your IP address. Only if Gmail or iCloud found that the sender is who
  it says, by DMARC or, without a rule of the domain, by its DKIM signature, and
  never for spam or a person at a mail provider. A site is asked about once a month,
  or once a week if it has no logo. Choosing all logos asks up to 200 sites of
  stored mail at once. It learns the IP address and that some mail app
  asks, not which mail or address. It may name an icon on another server.
- the AI that the user connected: to connect it, for a click on "Summarize" or
  "Write with AI" or a question about a summary, and without a click for mail in the
  list or for opened mail while the user has those summaries on. One of `api.anthropic.com`, `api.openai.com` with
  `auth.openai.com` for the sign-in, `openrouter.ai`,
  `generativelanguage.googleapis.com`, or Ollama at `127.0.0.1:11434`. Only this last
  one is without encryption, and it does not leave the computer.
- the statistics counter in `stats/`, only if you said yes, at most once a day
  over HTTPS. It gets the version, the system, the language of Barre and whether
  this is the first report ever, of the week or of the month. It learns the IP
  address, keeps only sums and takes the country from the address.
- what you click: a link, "Load images", "Unsubscribe"
- servers with images, for senders you trust or if you always load images

Windows checks the certificates. It may ask the issuer whether one was revoked.

A test with a fake network records the hosts that the engine asks for while it
adds an account, syncs, opens a hostile mail and sends. Clippy refuses the usual
ways to open a socket outside of `barre-net`.

### Connections

- `rustls` with the system's certificate store. TLS 1.2 or newer.
- No plaintext connections. STARTTLS is required, and buffered bytes are
  dropped before the handshake.
- No "ignore certificate errors" switch. A self-signed server (Proton Bridge,
  self-hosting) gets its certificate pinned for host and port, confirmed by the
  user. Servers on the internet from Barre's own list are never pinned.
  A changed certificate stops the account and says so.

### Login

- OAuth 2.0 in the system browser, loopback redirect on `127.0.0.1`, PKCE
  S256, `state` checked. Requests with another `state` are refused and the wait
  goes on. The listener closes with the right answer, when the user gives up, or
  after 5 minutes.
- Only the scopes for mail and the address. If the user does not grant mail,
  nothing is stored.
- A token is shown only to the servers of its own service.
- Access tokens stay in memory. The refresh token is in the encrypted database.
- Signing out or removing an account deletes the tokens and asks Google to
  revoke them. If that fails, Barre says so, unless it was closed a few seconds
  later. Microsoft has no address for that. "Reset Barre" only deletes them.

### Storage

- Database and attachments encrypted. The key is in the system keyring. On a
  work PC with a roaming profile, Windows copies that entry to the domain
  server.
- An opened attachment is written, not encrypted, to `open` in the folder of
  Barre. It is emptied on start, lock and exit.
- What opens the AI is in the encrypted database: a key, or both tokens of ChatGPT.
  The window only learns the name of the AI, the account and the models.
- Secrets are wiped from memory after use (`zeroize`, `secrecy`).
- Logs contain no mail content, addresses or secrets. If Barre cannot read an
  answer of a server, the log shows its shape: words of the protocol stay, all
  others become `aaa` and numbers `999`. The tests of `barre-core`
  stop if one of the words from the invented mails gets in.
- "Reset Barre" removes database, files, opened attachments, keys and tokens.

### App lock

- Optional passphrase. Argon2id derives a key that wraps the database key.
- A new passphrase has at least 12 characters. Repeats, rows of keys, common words
  and short ones without letters are refused. An older, shorter one still opens.
- Wrong passphrases make the next try wait, up to 5 minutes. Data is never
  destroyed by them.
- Turning the lock off takes the passphrase, and so does choosing another one:
  it is turned off first. Wrong ones wait the same way.
- Locked means the database is closed and the key is wiped. Sync and
  notifications stop. The window is covered at once. Work under way ends first:
  a mail being sent gets up to a minute.
- Locks after idle time, and when Windows locks or goes to sleep.
- Windows Hello may unlock later. A forgotten passphrase means reset and sync
  again; the mail is still on the server.

### Sandbox

Parsing mail, sanitizing HTML, decoding images and drawing designed mails, PDF pages
and text files run in `barre-worker`, a Windows process without network, user files
or keyring.

- It is a less privileged AppContainer (LPAC) without capabilities. Barre checks
  that before the process runs, and ends it if it is anything else.
- Each mail, file and picture gets a new process, so one mail cannot change how
  the next one is shown.
- A job allows 512 MB and one process, and ends it together with Barre. After 10
  seconds Barre ends it too.
- Only Barre may open the process and its threads. Two workers cannot reach each other.
- It gets two pipes and none of our environment variables. It can still read the
  files of Windows itself.
- Barre does not trust the answer: its size, the number of its parts and their
  nesting are limited, and a bitmap must have as many bytes as its size says. File
  names and the addresses of links are judged again.
- The pictures and pages of one mail get 400 MB in the window. What does not fit
  stays a plain file or an empty frame.
- If it crashes, that message shows an error and the app keeps running.

`crates/worker/tests/sandbox.rs` and `crates/platform/tests/attack.rs` prove the
limits on Windows. `crates/platform` is the only crate of ours with
`unsafe` code. What `vendor` holds of GPUI, its renderers and the parts for macOS,
has some too.

On Linux and macOS the worker locks itself in before it reads anything, and says
so. Barre sends it a mail only after that.

- Linux: Landlock takes away every file but the fonts, and TCP. A seccomp filter
  allows only what reading and drawing need, so there is no socket, no other
  program and no other process. 2 GB of address space. A kernel without Landlock
  (before 5.13) gets no mail to read at all.
- macOS: the Seatbelt sandbox denies all but reading the fonts of the system. It
  has no memory limit there.
- Both: no environment variables, no core dumps, and after 10 seconds Barre ends
  it. `crates/platform/tests/locked_in.rs` and `crates/worker/tests/reading.rs`
  try this.

### Process

- DLLs load from system and program folders only. Barre sets this before anything
  else.
- A crash writes neither a report nor a dump. This was tried with a wrong memory
  access and with `abort`. The worker inherits it.
- One instance at a time. A second start hands over a `mailto:` link or the path
  of an `.eml` file. Any program of the user can send that, so nothing else is
  accepted, and nothing is sent without the user.
- Optional: hide the window from screen capture. Screenshots and shared screens
  then show what is behind it.

### Reading mail

- Opening a mail causes no network request.
- Images load on click, without cookies or referrer. The sender's server then
  sees your IP address, and Barre says so. From a designed mail it can also learn
  how wide the page is and how sharp the screen. For trusted senders they load by
  themselves, but not from spam or if the check of the sender failed.
- Requests to addresses from a mail use only HTTPS on port 443, and only public
  IP addresses. This is checked for each connection, also after a redirect.
- HTML passes an allow-list sanitizer. No scripts, forms, frames or external
  CSS.
- A designed mail, such as a newsletter, is drawn in the sandbox with its own
  colors and layout. Barre gets a picture and the places of the links. The drawing
  loads nothing: it uses only pictures that Barre already has.
- In such a picture nothing can be moved over a link. The check below reads the
  letters where they are drawn, so it does not matter from which boxes of the mail
  they come. A click reaches one link only. Some tricks remain: letters set far
  apart, and a picture of a name. The tooltip of a link always shows its real domain.
- Only letters that change the picture can be marked and copied. A line under
  hidden text or a pattern behind it does not count. The edge of a neighbor can still
  let a single letter slip in.
- The text of a designed mail can hold more than its picture shows. An answer to
  such a mail shows the quoted text at once.
- Links show their real domain. A dialog opens first if the text names another
  domain or the domain is a look-alike (punycode).
- Tracking parameters are stripped. Only `https`, `http` and `mailto` open.
- SPF, DKIM and DMARC results come only from the header your own provider
  added. Headers the sender added are ignored.
- Apple's relay shows a sender under an address of its own that names the real
  one. Only iCloud checks that sender, so only there such mail can have its logo.
  Another provider only sees that Apple sent it.
- A first mail from an address, or a known name with a new address, is marked.
- Pictures, PDFs and text files are shown in the mail. Barre gets only pictures of
  their pages from the sandbox. Scripts, forms and links in a PDF do nothing.
- Text of a mail link that looks like a quoted message is never hidden in the
  composer.
- Attachments are never opened automatically in another program. Saved files get a safe name and
  the Windows "from the internet" mark. Programs and scripts can only be saved,
  after a second confirmation. Barre does not open them.
- A code to sign in is looked for in the text of the open mail, on this computer. It
  is copied only on a click and written to no log. The clipboard history of Windows
  can keep it.
- "Unsubscribe" uses the `List-Unsubscribe` header and only runs on click. A mail
  or a page asks first and shows the address.
- The list of newsletters offers the same, one click for each sender. Mail in
  spam is not listed, so that nobody answers a spammer from there.
- A calendar file is read in the sandbox. Only title, time and place are shown, as plain
  text. Nothing in it is clickable and nothing is answered.
- A filter acts on what a mail claims, so it only moves to archive, trash or a folder,
  marks as read and flags. It never deletes for good and never sends.
- A mail from a file is shown the same way. Nothing in it proves its sender.

### Printing

- The sandbox draws the message for paper. The header is a picture of its own, so
  nothing in the mail can change who it says it is from.
- Printing loads nothing. It uses the pictures that are on screen.
- The print dialog of Windows gets finished pictures, never HTML. What the printer or
  "Microsoft Print to PDF" keeps is not encrypted by Barre.
- "Save PDF" has the sandbox write the file from the same pages. It holds drawn text
  and pictures, no links, scripts or attached files. It can hold letters that are too
  pale to see, as a PDF from a browser can. It goes where you choose, is not encrypted
  and stays until you delete it.

### Writing mail

- The message is sent only over the encrypted connection to the account's own
  server, from an address of that account.
- A draft without a known sender is not uploaded.
- Recipients, subject and file names cannot add header lines or SMTP commands.
- The HTML part is built from the user's text with everything escaped. Only
  `https`, `http` and `mailto` become links, and never inside quoted or
  forwarded text.
- Barre does not send a mail again if the server may already have it. It notes
  that before the server gets the text, so a crash changes nothing.

### AI

- A key goes only to the service whose keys start like that. An unknown one goes
  nowhere.
- ChatGPT and OpenRouter sign in with the browser, as in "Login". The signature of the
  ID token is not checked, because it comes straight from the service over TLS. Its
  issuer, receiver, end and `nonce` are. Only the address to show is read from it.
- A renewal of the sign-in works once, so there is one at a time and its answer is kept
  even if the question is taken back.
- Anthropic lets no other app sign in with a Claude subscription. Barre starts the
  unchanged `claude.exe` from the folder of its installer or from `PATH`, without tools
  and without the user's own setup. The mail goes in through its input: other programs
  can read arguments. Barre never touches its sign-in.
- One request for each click. The summaries in the list and of opened mail ask without
  one, so they are off at first and go off with "Disconnect". In the list they take only
  unread inbox mail of the last three days that is no newsletter and has 500 to 12,000
  characters, or with "All" every inbox mail of up to 12,000 characters, at most as many
  in 24 hours as the user chose (no limit at first). A mail without an answer counts as
  well and is tried again a day later at the earliest, and after three in a row they wait
  ten minutes. An opened mail is asked about once each time it is opened, like a click on
  "Summarize".
- No request has tools, so an answer cannot do anything. No
  redirect is followed, and size and time are limited.
- The AI is told that the mail comes from somebody else, between marks that the mail
  cannot guess. A mail can still try to talk it into a wrong summary.
- An answer is plain text without invisible characters. No link in it can be clicked.
- A text for a mail is only shown. The user takes it and sends it.
- A mail that is too long is refused, never cut in silence.

### Privacy

- No accounts with us. Statistics only after a yes, without any identifier.
- No picture service such as Gravatar: it would learn who writes to you. Logos come
  with Barre (Simple Icons, CC0), or from the company's own site and are read in the
  sandbox. A sender without a
  checked address never gets one, because a logo makes a forged mail look real.
- Autoconfig sends only the domain of the address, over HTTPS, to the domain
  itself and then to the Mozilla database. The setup screen says so.
- Notifications show sender, subject and the start of a mail, as plain text. They
  can be limited to the number of new mails. There are none while Barre is locked,
  and locking takes them back.

### Build and release

- `Cargo.lock` is committed. CI runs `cargo deny` and `cargo audit`.
- Parsers that see mail or server data are fuzzed.
- A release is one package per system and what is signed about them: `latest.json`
  for Windows, which the updater of the installer (Bach) reads, and `release.txt`
  for macOS and Linux, which Barre reads. Each names the version and the SHA-256.
  One Ed25519 key signs both. A signature is checked before anything is believed,
  only a higher version is taken, and a file with another checksum is deleted. The public key is part of the program. The secret
  one is never in the repository. CI has it as a secret of the environment
  `release`, which the owner approves for each release. Whoever controls the
  owner's GitHub account can then sign an update. Signing by hand avoids that, see
  [release.md](release.md).
- Updates are downloaded and installed without asking, which whoever builds with a
  key decides for their users. For the `.deb` the system asks
  for the password. It is
  downloaded and installed after a click only. A downloaded file lies in a folder of
  the user until it is installed, so another program of the same user could swap it,
  as it could swap the installed app.
- The installer needs no administrator rights. It checks each file against its
  SHA-256, unpacks beside the old files, and puts the old ones back if a step fails.
- Start with Windows is off unless the user turns it on. It is one entry for this
  user in `CurrentVersion\Run`.
- Uninstalling ends a running Barre and removes the entries in Windows and the sandbox. It asks whether to
  delete the mail as well. Unencrypted copies of attachments are always deleted.
- Before a public release: an independent security review. Until then the
  README says Barre is not audited.
