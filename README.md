# Barre

A secure desktop mail client for iCloud, Gmail, Outlook and any IMAP server,
written in Rust with [GPUI](https://crates.io/crates/gpui).

**Status:** early. Accounts with a password work. Sign-in with Google and
Microsoft comes next. `--demo` shows invented mail. Not audited, and version 1
will have no end-to-end encryption.

- Your mail stays on your computer and at your provider. No Barre server, no
  telemetry.
- Mail, passwords and tokens are stored encrypted. The key is in the system
  keyring, on request behind a passphrase.
- Remote images and trackers are blocked by default.
- Windows first. macOS and Linux later.

## Docs

- [Design spec](docs/superpowers/specs/2026-12-23-barre-design.md)
- [Plan](docs/superpowers/plans/2026-12-23-barre-plan.md)
- [Security](docs/security.md)
- [UI](docs/design.md)
- [Privacy](docs/privacy.md)
- [Google sign-in setup](docs/google-login.md)
- [Contributing with agents](AGENTS.md)

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your choice.
