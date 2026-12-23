# Security model

## What we protect

Passwords, tokens, mail content, contacts, and the fact that a mail was opened.

## Who attacks

| Attacker | Tries |
| --- | --- |
| A sender | tracking pixels, phishing links, fake names, malicious HTML and attachments |
| Someone on the network | downgrade to plaintext, fake certificates, STARTTLS injection |
| A broken or hostile server | oversized or malformed data |
| Someone with the disk | reading the local mail store |
| A bad dependency | code in our build |

Out of scope: malware already running as the signed-in user.

## Rules

### Connections

- `rustls` with the system's certificate store. TLS 1.2 or newer.
- No plaintext connections. STARTTLS is required, and buffered bytes are
  dropped before the handshake.
- No "ignore certificate errors" switch. A self-signed server (Proton Bridge,
  self-hosting) gets one pinned certificate per account, confirmed by the user.

### Login

- OAuth 2.0 in the system browser, loopback redirect, PKCE S256, `state`
  checked, listener closed after one request.
- Smallest scopes. Signing out revokes and deletes the tokens.

### Storage

- Database and attachments encrypted. The key is in the system keyring.
- Secrets are wiped from memory after use (`zeroize`, `secrecy`).
- Logs contain no mail content, addresses or secrets.

### Reading mail

- Opening a mail causes no network request. Remote images load only on click,
  per sender if wanted.
- HTML passes an allow-list sanitizer. No scripts, forms, frames or external
  CSS.
- Links show their real domain. Flag a mismatch with the link text and
  look-alike (punycode) domains.
- Show SPF, DKIM and DMARC results from the provider's
  `Authentication-Results` header.
- Attachments are never opened automatically. Saved files get a safe name and
  the Windows "from the internet" mark. Programs and scripts need a second
  confirmation.

### Sender avatars

Generated locally from the address. No Gravatar or favicon lookups.

### Autoconfig

Only the domain of the address is sent, over HTTPS, to the domain itself and
then to the Mozilla database. The setup screen says so.

### Build

- `Cargo.lock` is committed. CI runs `cargo deny` and `cargo audit`.
- Parsers that see mail or server data are fuzzed.
- Releases and updates are signed.
