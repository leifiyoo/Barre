---
name: barre-security
description: Security checklist for Barre. Use when code touches the network, TLS, login, mail parsing, HTML, links, attachments, files, storage, logging or dependencies.
---

# Security review

Mail is hostile input. Senders, servers and attachments are written by
strangers.

Read `docs/security.md`, then answer every line that applies to the change. A
change is done when each answer is "yes" or the line does not apply.

## Connections

- TLS 1.2 or newer, certificate checked, no plaintext fallback?
- STARTTLS: abort if it is missing, and drop bytes buffered before TLS?
- Every read bounded in size and time?
- New destination? It is listed under "Network" in `docs/security.md`, and no
  mail data reaches a server of ours.

## Login and secrets

- OAuth in the system browser with PKCE and a checked `state`?
- Secrets only in the keyring or the encrypted database?
- Secrets absent from logs, errors, `Debug` output, URLs and test fixtures?

## Mail content

- No remote request caused by opening a mail?
- HTML sanitized with an allow list before display?
- Link target shown, and a mismatch with the link text flagged?
- Attachment names sanitized, nothing opened automatically?
- Header values stripped of CR and LF before they are sent?

## Code

- Malformed input returns an error, never a panic?
- A test feeds this code broken or hostile input?
- New dependency: needed, maintained, allowed by `cargo deny`?
