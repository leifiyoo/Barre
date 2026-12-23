# Barre design spec

Date: 2026-12-23. Status: proposed, waiting for approval. "Barre" is a working
name.

## Intent

A desktop mail client in Rust and GPUI that works with every common provider,
is safe by default and looks and moves better than the usual mail app.

## Goals

- iCloud, Gmail, Outlook and Microsoft 365, Yahoo, Fastmail, GMX, WEB.DE,
  Proton (through Bridge) and any IMAP/SMTP server.
- Adding an account takes an address and one sign-in.
- Read, search, write, send, organize. Works offline on synced mail.
- Hostile mail cannot run code, phone home or leak secrets.

## Not in version 1

Calendar, contacts sync, POP3, Exchange (EWS), mobile, a Barre server, PGP,
AI features.

It fails if it works but is slow on a large mailbox, shows a tracker pixel, or
looks like a generic component demo.

## Providers

| Provider | Receive | Send | Sign-in |
| --- | --- | --- | --- |
| iCloud | `imap.mail.me.com:993` TLS | `smtp.mail.me.com:587` STARTTLS | app-specific password |
| Gmail | `imap.gmail.com:993` TLS | `smtp.gmail.com:465` TLS | OAuth, or app password |
| Outlook, Microsoft 365 | `outlook.office365.com:993` TLS | `smtp.office365.com:587` STARTTLS | OAuth only |
| Yahoo, AOL | IMAP | SMTP | app password |
| Fastmail | IMAP (JMAP later) | SMTP | app password |
| GMX, WEB.DE | IMAP, switched on in their settings | SMTP | password |
| Proton | Bridge on localhost | Bridge on localhost | Bridge password |
| Other | autoconfig or manual | autoconfig or manual | password |

### Limits we do not control

- **Gmail OAuth** needs a Google Cloud client. While that client is in
  "Testing", sign-ins expire after 7 days. A public release needs Google's
  verification, and possibly a yearly security assessment. Until then app
  passwords work.
- **Microsoft** needs an app registration in Entra ID.
- **Proton** Bridge requires a paid Proton plan.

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
   scripts, no network). **Picked.** Version 1 ships part 1.

### Components

1. Everything on plain GPUI. A good text editor is months of work.
2. **Own primitives, plus `gpui-component` for text input and the composer.**
   **Picked**, after a spike confirms it matches our GPUI version.

## Architecture

```
crates/core    accounts, store, search, sync scheduling. No network, no UI.
crates/net     TLS, IMAP, SMTP, OAuth, autoconfig
crates/mime    parse, sanitize and build messages
crates/app     GPUI app, binary `barre`
```

- The engine runs on its own Tokio runtime. The UI sends commands and receives
  events over channels.
- Sync: newest headers first, bodies on demand and in the background, IMAP IDLE
  for new mail.
- Store: one SQLCipher database with FTS5 search. Its key is in the system
  keyring. Attachments are encrypted files.
- OAuth tokens live in the encrypted database: Windows Credential Manager
  entries are limited to 2560 bytes.

## Left to the builder

Exact schema, sync batch sizes, crate versions, module layout inside each
crate.
