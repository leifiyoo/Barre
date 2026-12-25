# Barre

A secure desktop mail client for iCloud, Gmail, Yahoo, GMX, WEB.DE,
T-Online and other providers, or your own IMAP server,
written in Rust with [GPUI](https://crates.io/crates/gpui).

**Status:** early. Barre works with real iCloud and Gmail accounts, but has seen
little use so far. Outlook does not work yet: Microsoft takes no passwords from
mail apps, and its sign-in is built but tested only against a fake service. Sign-in with Google or Microsoft needs a client of your own, see
[the setup](docs/google-login.md). `--demo` shows invented mail. Not audited, and
version 1 will have no end-to-end encryption.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/mail-dark.png">
  <img alt="Barre with an open message, showing invented mail" src="docs/images/mail-light.png">
</picture>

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
- [Releasing](docs/release.md)
- [Google and Microsoft sign-in setup](docs/google-login.md)
- [Contributing with agents](AGENTS.md)

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your choice.
