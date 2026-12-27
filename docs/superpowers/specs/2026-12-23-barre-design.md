# Barre design spec

Date: 2026-12-23. Status: approved, being built. "Barre" is a working
name.

## Intent

A desktop mail client in Rust and GPUI that works with every common provider,
is safe by default and looks and moves better than the usual mail app.

## Goals

- iCloud, Gmail, Outlook and Microsoft 365, Yahoo, Fastmail, GMX, WEB.DE,
  T-Online, freenet, Posteo, mailbox.org, mail.de, Vodafone, 1&1, Zoho, Proton
  (through Bridge) and any IMAP/SMTP server.
- Adding an account takes an address and one sign-in.
- Works offline on synced mail.
- Hostile mail cannot run code, phone home or leak secrets.
- Mail data never passes through a server of ours.

It fails if it works but is slow on a large mailbox, shows a tracker pixel, or
looks like a generic component demo.

## Version 1

| Area | What |
| --- | --- |
| Accounts | several at once, aliases, signature and sender name per account |
| Reading | unified inbox, conversations, attachments, safe links, unsubscribe |
| Writing | plain and simple rich text, drafts synced to the server, drag and drop, outbox that retries, undo send |
| Organizing | archive, delete, move, flag, mark as spam, block sender, folders and Gmail labels |
| Finding | local full-text search, server search for older mail |
| System | notifications, `mailto:` links, open `.eml` files, updates |
| Settings | see `docs/design.md` |
| Keyboard | every action, plus a command search |

**Later:** PGP (1.1), JMAP, macOS and
Linux, filters. Snooze: see `2026-12-25-filters-snooze-design.md`.

**Never or not planned:** calendar, contacts sync, POP3, Exchange (EWS),
mobile, AI features, telemetry.

Version 1 has no end-to-end encryption. The README must say so.

## Quality targets

Measured with a 100,000 message mailbox: inbox visible within 1 s of start,
search results within 200 ms, scrolling at the display's refresh rate, typing
never waits on network or disk.

Measured on 24 December 2026 with 100,000 invented messages, release build:

| What | Result |
| --- | --- |
| engine start to the first 200 rows, to all rows | 71 ms, 0.70 s |
| program start to window | 0.9 s, 1.2 s the first time |
| search | 4 to 183 ms |
| back to the inbox | 14 ms |
| idle | 0 % CPU |
| 600 scroll steps | 14 % of one core |
| memory | 180 MB, and flat after opening 2,400 messages |

Not measured: the refresh rate itself, 24 hours of running, and the step from an
older database with this many messages. Repeat rows 1, 3 and 4 with
`cargo test --release -p barre-core --lib quality_targets -- --ignored --nocapture`.

## Providers

| Provider | Receive | Send | Sign-in |
| --- | --- | --- | --- |
| iCloud | `imap.mail.me.com:993` TLS | `smtp.mail.me.com:587` STARTTLS | app-specific password |
| Gmail | `imap.gmail.com:993` TLS | `smtp.gmail.com:465` TLS | Sign in with Google, or app password |
| Outlook.com, Microsoft 365 | `outlook.office365.com:993` TLS | `smtp-mail.outlook.com:587` / `smtp.office365.com:587` STARTTLS | Sign in with Microsoft |
| Yahoo, AOL | IMAP | SMTP | app password |
| Fastmail | IMAP | SMTP | app password |
| GMX, WEB.DE | IMAP, switched on in their settings | SMTP | password |
| T-Online | `secureimap.t-online.de:993` TLS | `securesmtp.t-online.de:465` TLS | e-mail password |
| freenet, Posteo, mailbox.org, mail.de, Vodafone, 1&1, Zoho | in `providers/listed.rs` | | password |
| Proton | Bridge on localhost | Bridge on localhost | Bridge password, paid plan |
| Other | autoconfig or manual | autoconfig or manual | password |

## Gmail sign-in

The user clicks "Sign in with Google", allows access in the browser and is
done. Servers and settings are filled in. This is OAuth with Barre's own
client; there is no password to copy.

What Google asks of us:

| Who uses it | Needed |
| --- | --- |
| Up to 100 people | Nothing. They click past an "unverified app" warning once. |
| More than 100 | Free verification: home page, privacy policy, domain, demo video. |

The yearly paid security assessment applies to apps that can reach the data
from or through a third-party server. Barre cannot, so by Google's current
pages it does not apply. Google decides at verification time.
Sources: [restricted scopes](https://developers.google.com/identity/protocols/oauth2/production-readiness/restricted-scope-verification),
[when verification is not needed](https://support.google.com/cloud/answer/13464323).

The Google client must be published "In production". In "Testing", sign-ins
expire after 7 days. Setup steps: `docs/providers/`.

**Fallback:** an app password, for people who do not want the warning or whose
account blocks unverified apps. It needs 2-Step Verification.

**Rejected:** using another mail app's client ID (that is posing as that app,
and Google can block it at any time), and signing in inside an embedded browser
to reuse its cookies (Google blocks it, and it hands us the whole account).

## Approaches

### Mail engine

1. **Own engine on focused crates** (`async-imap`, `lettre`, `mail-parser`,
   `mail-builder`, `oauth2`, `rusqlite`). More work, full control over every
   byte that touches hostile input. **Picked.**
2. An all-in-one mail library. Faster start, younger code, their sync model.
3. A web UI with a JavaScript mail stack. Rejected: GPUI is required.

### HTML mail

GPUI cannot render HTML.

1. **Native reader.** Sanitize, then draw text, links, images and simple tables
   with GPUI. Very small attack surface. Heavy newsletters look plainer.
2. A sandboxed WebView2 for every HTML mail. Looks like the original, brings a
   browser engine into the reading path.
3. **Native first, "Show original" later** in a locked-down WebView2 (no
   scripts, no network). Version 1 shipped part 1.

Since 24 December 2026 designed mails are drawn in the sandbox instead, see
`2026-12-24-clean-look-design.md`.

### Components

1. Everything on plain GPUI. A good text editor is months of work.
2. **Own primitives, plus `gpui-component` for text input and the composer.**
   **Picked.** Checked: `gpui-component` 1.1.0 and `gpui` 0.3.0 build together
   and open a window. Umlauts and Japanese characters sent to the real window
   arrive in the text field. Input method composition passes a test at GPUI's
   input interface. It has not been tried with a real input method yet.

## Architecture

```
crates/app       GPUI app, binary `barre`
crates/core      accounts, store, search, sync, secrets
crates/net       TLS, IMAP, SMTP, OAuth, autoconfig
crates/mime      parse, sanitize and build messages
crates/worker    binary `barre-worker`: runs `mime` and image decoding in a sandbox
crates/platform  Windows calls: sandbox, lock events, screen capture
```

- `app` talks to `core`. `core` uses `net`, and reaches `mime` through the
  worker.
- The engine runs on its own Tokio runtime. The UI sends commands and receives
  events over channels.
- Sync: newest headers first, bodies on demand and in the background, IMAP IDLE
  for new mail, CONDSTORE where the server has it, reconnect after sleep and
  network changes.
- Gmail: read labels and conversation ids (`X-GM-EXT-1`) and store each message
  once.
- Store: one SQLCipher database with FTS5 search. Its key is in the system
  keyring. Attachments are encrypted files.
- OAuth tokens live in the encrypted database: Windows Credential Manager
  entries are limited to 2560 bytes.

## Left to the builder

Exact schema, sync batch sizes, crate versions, module layout inside each
crate. Small decisions are made while building and written down here.

Decided in milestone 1:

- Store tests live inside `crates/core`, so no raw database connection has to be
  public.
- The database is opened through `Store::open_with_keyring`. A lock file beside
  it (`<name>.lock`) lets one start at a time look for the key, create it and
  create the database.
- The keyring entry uses the default persistence of Windows Credential Manager,
  "Enterprise".

Decided in milestone 2:

- Inter comes as three static files. GPUI 0.3 does not find the variable font
  through DirectWrite.
- GPUI 0.3 cannot scale an element. A pressed control changes its color
  instead, and new content fades in without the old one fading out.
- The app marks a message as read after the set delay. `Open` alone does not.
- `Opened` names its account. An answer is sent only from an address of that
  account. If the account is gone, the user has to choose the sender.
- `Send` and `SaveDraft` carry an `Outgoing`: the draft, stored files to take
  along and the draft it replaces.
- Attachments are limited to 18 MB together. Base64 turns that into about 25 MB,
  which most providers accept.
- A link with a user name in it (`https://bank.example@evil.example`) is not
  opened at all.
- A file is saved without a question only if its ending is known to be harmless.
- Settings have their own pages. The setting module of `gpui-component` does not
  fit into 480 px.
- The provider is guessed from the address in the app until milestone 6.
- `Ctrl L` without a passphrase asks for a new one. Locking saves an open draft
  first, then drops everything that holds mail.
- The engine locks only when the app sends `Lock`. When the idle time is over or
  Windows locks, the app saves an open draft and then sends it.
- Every sent mail has a ticket. The window keeps the mail until the engine has
  answered and undo is over, so neither an error nor undo can lose it.
- A draft keeps recipients that are not finished. They cannot be sent.
- A draft from an address that is gone has no sender until the user picks one.
- Long hosts lose their start, never their end, because the end says whose they
  are.
- Whether to look for updates is asked once, after the first account.
- `Lock after`, `Hide from screen capture` and `Check for updates` are only
  stored so far. They take effect in milestones 6, 9 and 10. "Open log folder"
  comes with the log in milestone 4.
- The text size of Windows is read once at the start.
- Screen readers: Windows UI Automation returns the folders, the list and the
  whole text of an open message. Narrator itself was not tried.

Decided in milestone 3:

- The sandbox is a less privileged AppContainer, stricter than a normal one. A
  normal one could still open sockets and start programs in a trial.
- `barre-platform` calls Windows directly. The crate `rappct` cannot start a
  container without capabilities.
- Windows registers the container once for each user, as `Barre.Worker`, which
  makes a folder in `AppData\Local\Packages`. Uninstalling removes it
  (milestone 10).
- Outside of `Program Files`, Barre adds the right to read `barre-worker.exe` for
  the container to that file.
- Each request starts a new process, about 10 ms on the owner's computer.
- Tracking parameters are removed while a mail is parsed. Changing the setting
  applies the next time a mail is opened.
- Only login checks of the account's own provider count, by exact name, and only
  for the shown sender. A damaged header counts as failed.
- Link text that ends in `.md` or `.rs` counts as a host, because these are real
  top-level domains.
- What is too long ends with "The rest of this message is too long to show.":
  20,000 tags, 2 MB of text, 3 MB of blocks, 1,000 parts, 24 nested blocks.
- Pictures over 30 MB or 40 megapixels are refused. Larger ones than 2,000 by
  8,000 pixels are scaled down.
- `build` refuses unfinished addresses, and addresses with other than ASCII
  letters before the `@`. The time zone of a sent mail is UTC, and its id is
  random with the domain of the sender.
- Without a known charset in the header, text is UTF-8 if it can be, then what
  the HTML names, then Windows-1252.
- A plain text gets at most 20,000 links.

Decided in milestone 4:

- Only whole messages are stored, as encrypted files. They are parsed anew each
  time they are opened, and attachments are taken out on demand.
- A message is known by its Gmail id. Elsewhere it is known by its header lines,
  size and time of arrival. Two mails that agree in all three and lie in
  different folders count as one, because a move looks the same. In one folder
  they stay two.
- Until milestone 8 the list has one row for each message, with the size of its
  conversation.
- The time of arrival sorts the list, unless the written date is more than a
  week older.
- Limits: 2 MiB for a line, 64 KB of headers and 50 MB for a message. Headers
  come in batches of 200, lists of ids in ranges of 100,000.
- Messages come in parts of 1 MiB. New mail and what the user opens go between
  two parts.
- A message that fails three times in the background is left alone until Barre
  starts again or the user opens it. One that cannot be read is tried once.
  After three refusals in a row Barre pauses until the next check of all
  folders.
- If the headers of a mail cannot be read, the whole message fills them in.
- A message is deleted here after two checks in a row found it in no folder. It
  could have moved into a folder that was checked a moment before.
- A folder list without an inbox is an error. It must not look like a mailbox
  whose folders were deleted.
- Spam and trash are fetched only when opened. Search and Flagged leave them out.
- Each account has two connections, one that works and one that waits for new
  mail. Every 3 seconds the working one opens the inbox again, one command, and
  compares only if the server describes it differently. So new mail shows even
  if the server does not tell. Every 60 seconds it compares the inbox anyway, for
  flags. If the second connection fails, it is tried again after 1, 3, 7 and then
  every 15 minutes. All folders are checked every 10 minutes.
- During a long first sync, new mail shows up only at its end.
- A server without `UIDPLUS` keeps deleted messages marked as deleted. Barre
  hides them.
- A rejected sign-in or a changed certificate stops the account until the user
  acts. Repeated wrong tries could lock it at the provider.
- A server that says it is busy gets at least 2 minutes. Its words decide only if
  it sent no code for a wrong password.
- At most three opened messages are read at a time.
- A sender is known after the user wrote to them, or after an earlier mail
  outside of spam and trash. A name or address that looks like one the user
  wrote to, or a name that shows another address, makes them a stranger. So
  does a whole message that names another sender than the list.
- Login checks count from `mx.google.com` for Gmail, and from
  `dmarc.icloud.com`, `dkim-verifier.icloud.com` and `spf.icloud.com` for
  iCloud. Milestone 6 moves them to the providers.
- Data is in `%LOCALAPPDATA%\Barre`. `barre-worker.exe` has to be beside
  `barre.exe`.
- The log holds account numbers and kinds of errors. It starts over at 512 KB
  and keeps one old file.

Decided in milestone 5:

- A sent mail waits in the outbox for the undo time and 2 seconds more, so a
  click in the last moment counts. After that undo says "This mail is already on
  its way." The mail opens again only once it was really stopped.
- Barre retries after 30 seconds, then later and later, up to 15 minutes. After
  8 answers of "try again later" the mail counts as not sent. A mail that waits
  for the network goes out as soon as it is back.
- If the connection breaks after the content was sent, Barre does not know
  whether the server has the mail. It looks into the Sent folder. If it is not
  there, the mail stays in the outbox and the user decides. It is never sent
  twice without being asked.
- A rejected sign-in or certificate also leaves the mail in the outbox with the
  reason.
- Barre puts a copy into the Sent folder, except at Gmail, which does it by
  itself. Microsoft is settled in milestone 7. Until then two copies are better
  than none.
- Actions show at once and wait until the server has them, also after a
  restart. A sync does not undo what still waits.
- A mail that comes back under a new number is recognized by its content, so
  opening it does not fetch it again.
- A draft is saved 2 seconds after the last change and when the window closes.
  The server gets it 10 seconds later.
- A draft that could not be saved counts as changed. If its window is closed
  already, it opens again with the reason, once.
- While a mail is in the outbox, its draft is hidden.
- A draft whose sender belongs to no account stays on this computer. Any provider
  could be the wrong one.
- Barre takes up to 5 seconds after its window closed to finish what was asked
  for, also a mail that is being sent.
- New mail is fetched before waiting changes go to the server. A change that
  broke the connection 4 times waits 10 minutes, so it cannot block the account.
- Uploading a mail may take 20 minutes, other steps far less.
- Removing an account says how many of its mails only this computer has.
- Formatting is written as plain marks: `**bold**`, `*italic*`, `- item` and
  `[text](https://...)`. They stay visible while writing. If there are any, the
  mail also has an HTML part. The plain part keeps them, so a draft opens again
  as it was.
- Quoted and forwarded text is never formatted, and a sender's name loses its
  marks in an answer. Otherwise a stranger could hide a link in the user's own
  mail.
- Suggestions are up to 5 people the user wrote to, most often first. A whole
  address that was typed is never swapped for a suggestion.

Decided in milestone 6:

- Barre knows the servers of Gmail, Outlook, iCloud, Yahoo, AOL, Fastmail, GMX,
  WEB.DE and those in `providers/listed.rs`. For another domain it asks that domain and then Mozilla's list.
  Both get the domain, never the address. If neither knows it, the user types
  the servers.
- iCloud wants the part before the `@` for incoming mail and the whole address
  for sending. So each server can have a user name of its own.
- Incoming is checked before outgoing. A wrong password then counts as one
  failure at the provider, not two. Nothing is stored before both accept it.
- A certificate that nobody vouches for can be accepted only for servers that
  are not in Barre's own list. The host decides, not the address: a company
  domain can be at Google. It counts for one host and port. If both servers
  show the same one, Barre asks once.
- Removing the last account of a server also forgets its certificate.
- The passphrase protects the key in the keyring, not the database, so setting,
  changing or removing one is quick and never rewrites mail. The keyring alone
  says whether there is one.
- Argon2id uses 64 MiB and 3 passes. The record holds these numbers, so they can
  grow later.
- The first 4 wrong passphrases cost nothing. Then the wait doubles from 1 second
  up to 5 minutes. A try counts before it is checked, and starting Barre again
  does not reset it.
- The window covers itself first and then tells the engine to lock. The engine
  finishes what it is doing, such as removing an account, and closes the
  database. A mail that is already being sent may take up to a minute.
- Setting another passphrase or turning the lock off does not ask for the old
  one. Whoever sits at an unlocked Barre can read everything anyway.
- "Forgot passphrase" on the lock screen deletes all data after a question. It
  needs no passphrase, because whoever can start Barre can also delete its files.
- "Delete all data" deletes the keys first. If it stops in the middle, nobody can
  read the rest. It also works when the database cannot be opened.

Decided in milestone 7:

- Google gets the address `http://127.0.0.1` with a free port to come back to,
  Microsoft `http://localhost`, because each ignores the port only there. Barre
  listens on `127.0.0.1` in both cases.
- The mail server decides whether a sign-in belongs to the address, not the name
  in the answer of the service. If it refuses, Barre says who signed in in the
  browser.
- With a sign-in in the browser the servers are those of the service. Typed
  servers are ignored, and an account with other servers cannot switch to it.
- All connections of an account share one access token. It is renewed 5 minutes
  before it ends. If a server refuses it earlier, Barre gets one new token and
  then asks the user to sign in.
- A service that cannot be reached does not sign anybody out.
- Without a client in the build, Gmail falls back to the app password. Microsoft
  takes no passwords, so Barre asks for a client ID that the user registered,
  and keeps it in its settings. There is no such field for Google: it needs an
  ID and a secret, and the app password is easier.
- Signing out at Google ends the sign-in for all copies of Barre of this person.
  Google offers nothing smaller.
- At Gmail, "Archive" moves a mail to "All mail", which takes the inbox label
  away. A mail deleted under one label leaves the others with the next sync.

Decided in milestone 8:

- `before:` means before that day starts, `after:` from that day on, both in the
  time zone of the computer.
- `subject:`, `is:unread`, `is:pinned` and `larger:10mb` narrow a search too.
  The server is asked for the subject words as any text.
- "Search the server" also stands below results. It looks through all folders
  except trash and spam, at Gmail only through "All mail", and takes the newest
  500 hits of each folder. All servers together get 90 seconds. An account that
  gave no answer or refused is named. Servers cannot look for attachments.
- One message of a conversation is unfolded at a time. A line opens at its
  oldest unread message, or else at the newest.
- Archive, delete, move, "Mark as read" and "Remove flag" act on all messages of
  a conversation in the shown view. "Spam", "Flag" and "Mark as unread" act on
  the open one only. Anyone can write a mail that joins a conversation, and it
  must not take the others with it.
- Search, Flagged, Drafts and Outbox do not group.
- A notification says sender, subject and the start of the text, unless this is
  turned off. New mail up to 5 MB is fetched before it is announced for this. The
  AI is not asked: it gets nothing without a click.
- More than 3 new mails become one notification. There are none while Barre is
  locked or its window is active. They are taken back on locking and closing.
- Mail from a blocked sender goes to spam when it arrives and is not announced.
  Blocking also moves what is in the inbox. Undo takes back both.
- Images of a trusted sender load without a click only if the mail passed DMARC,
  where the provider reports it. Where it does not, trust alone is enough. They
  never load by themselves in the spam folder or after a failed check, also not
  with "Always".
- One message loads at most 100 images and 50 MB, each up to 10 MB. One that is
  too large counts as 10 MB.
- "Unsubscribe" sends the one-click request at once. A mail or a page asks first
  and names the address, because the sender chose it.
- An attachment opens from `%LOCALAPPDATA%\Barre\open`, read-only. The folder is
  emptied when Barre starts, locks and ends. What another program still holds
  goes the next time.
- Barre registers as a mail app only after a click in the settings. The user then
  chooses in Windows.
- A `mailto:` link fills in recipients, copies, subject and text. Hidden copies
  and files are ignored. In a message it opens the composer, not another app.
- A mail from a file is only in memory. It can be answered and forwarded, but not
  moved or flagged. Results of login checks in it are ignored.
- The demo may run beside Barre, because it has no data.

Decided in milestone 9:

- The speed test is an ignored test of `barre-core`, not a benchmark with a tool
  of its own. It needs the internals of the engine.
- A start shows the 200 newest messages first and reads the rest after that.
- If the stored mail cannot be opened, a page says why and offers "Try again" and
  "Delete all data". Barre does not lock over this page. Accounts and folders are
  read before the mail counts as open. Damage that shows up later is named in a
  sentence, and Barre keeps running.
- On a full disk Barre says so and removes the half-written file.
- A contrast theme of Windows replaces the colors of Barre. A change while Barre
  runs counts only if Windows reports new colors.
- Panes follow the text size: a window counts as smaller by as much as the text is
  larger. At 160 % a window of 1200 px shows two panes.
- Keys mark messages only while the list is on screen.
- `J` and `K` move what a screen reader reads, while the window keeps the focus for
  the shortcuts.

Decided in milestone 10:

- The installer is made with Bach from `packaging/bach.toml`. It replaced an NSIS
  script of our own on 2026-12-24.
- Barre is installed for one user, in `%LOCALAPPDATA%\Programs\Barre`, without
  administrator rights. The mail stays in `%LOCALAPPDATA%\Barre`.
- The C runtime is part of the programs. A clean Windows does not have it.
- A build without a key in `packaging/update.pub`, or one that came in none of
  the four packages, cannot update itself. It only says that a newer one is out.
- Since 2026-12-26 Barre updates without a switch and without asking, on the wish of
  the owner. It looks at the start, when the window closes or comes back, when it
  ends and every four hours, downloads in the background, shows a small card and
  installs on "Restart" or when it ends. Nothing is installed without a signature.
- A copy that cannot install (a beta, no key, no package) still looks, betas too, and
  opens the page of the release. "Updates by hand" was of no use to anyone. A build
  knows its release from `BARRE_RELEASE`, because all betas have the same version.
- Windows and, since 2026-12-27, macOS use the updater of the Bach installer, which
  also runs while Barre is closed. Linux keeps Barre's own: the files of the archive
  are swapped, and `apt` installs the `.deb` after asking for the password. The same
  key signs both, because a secret key of minisign holds the key that Bach wants.
- On macOS the disk image holds the installer of Bach, with the same window as on
  Windows. It puts Barre into the `Applications` folder of the user, without a
  password. Dragging the app over is gone, and with it our code that swapped it.
- "What's new" opens the notes of the release on GitHub, so that Barre shows no text
  from the network.
- The workflow signs a release with a secret that the owner approves for each one.
  By hand stays possible.
- `barre.exe --uninstall` takes back what Barre wrote into Windows, because only
  Barre knows that. The uninstaller calls it with `--ask`, and Barre asks whether to
  delete the mail. Bach can delete a folder, but not the key in the keyring.
- Without a console, a start that fails is explained in a message box.

Decided after the first try with a real iCloud account:

- Where a provider has app passwords, Barre leaves out spaces and invisible
  characters in what was pasted. Any other password stays as typed.
- iCloud gets the name before the @ first. If it refuses, Barre tries the whole
  address once and keeps what worked, as Apple tells people to do.
- Barre registers the sandbox with Windows once each time it runs, not for each
  mail. Two registrations at once break each other, and the first sync reads
  many mails at once.
- If a server says that a folder is empty, a search in it may stay without a list.
- An answer that Barre cannot read is logged by its step and its shape, because
  nobody but the user can ask that server again.
