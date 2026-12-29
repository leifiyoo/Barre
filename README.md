# Barre

A desktop mail client for Windows, Linux and macOS that runs on your computer. No Barre server,
no account with us, and anonymous statistics only if you agree. Barre talks directly to your mail provider.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/mail-dark.png">
  <img alt="Barre with an open message, showing invented mail" src="docs/images/mail-light.png">
</picture>

## What it does

- Several accounts, one inbox for all of them, conversations and search.
- `Ctrl K` finds mail, people, folders and actions.
- Send later, undo send, reminders, filters and snippets.
- Unsubscribe from newsletters in one place.
- Mail and passwords are stored encrypted. You can lock Barre with a
  passphrase.
- Remote images are held back, and tracking is stripped from links.
- AI is optional and off until you connect one.

It is written in Rust with [GPUI](https://crates.io/crates/gpui).

**Status:** early. It works with real iCloud and Gmail accounts, but has seen
little use so far. The Microsoft sign-in has only been tested against a
stand-in. It is not audited, and version 1 has no end-to-end encryption.

## Try it

[Releases](https://github.com/leifiyoo/Barre/releases) has test builds for Windows, macOS and
Linux. Nobody signed them, so Windows and macOS ask before the first start. Barre says
when a newer one is out. A signed release is also downloaded and installed by itself.

## Build it

You need Windows and:

- [Rust](https://rustup.rs). The repository picks version 1.100.1 by itself.
- The C++ build tools of Visual Studio.
- [Strawberry Perl](https://strawberryperl.com), to build the encryption.

```powershell
git clone https://github.com/leifiyoo/Barre
cd Barre
$env:OPENSSL_SRC_PERL = "C:\Strawberry\perl\bin\perl.exe"
cargo build --release -p barre -p barre-worker
cargo run --release -p barre
```

The first build takes a while. To look around without an account, add
`-- --demo` to the last command. It shows invented mail.

For an installer, run `packaging\build.ps1`. What it needs is in
[Releasing](docs/release.md).

### Linux and macOS

```sh
git clone https://github.com/leifiyoo/Barre
cd Barre
cargo install cargo-about --version 0.9.3 --locked --features cli
./packaging/unix/build.sh
```

This puts a `.deb` and a `.tar.gz`, or on a Mac a `.dmg`, into `dist/`. You need
Rust, Perl and Python 3, on a Mac also the Xcode command line tools, on Ubuntu
also these libraries:

```sh
sudo apt install build-essential libxkbcommon-dev libxkbcommon-x11-dev \
  libwayland-dev libx11-xcb-dev libxcb1-dev libasound2-dev libfontconfig-dev \
  libfreetype-dev
```

Both are newer than the Windows version. Not there yet: hiding the window from
screen capture. There is no print button: "Save PDF" writes the file and opens
it, and you print from there. On Linux, spell checking needs word lists such as
`hunspell-de-de`, and the icon in the panel needs a desktop that shows such icons,
as Ubuntu and KDE do.

macOS asks before it opens a downloaded build, because nobody signed it: open it
once, then allow it under System Settings, Privacy and Security.

## Add your account

Barre has no access of its own to any provider. You create an app password, or
for Outlook a client ID, in your own account. Type your address into Barre and it
shows what to do.

| | |
| --- | --- |
| [Gmail](docs/providers/gmail.md) | app password |
| [iCloud](docs/providers/icloud.md) | app-specific password |
| [Yahoo and AOL](docs/providers/yahoo.md) | app password |
| [Outlook and Microsoft 365](docs/providers/outlook.md) | a client ID of your own, free |
| [GMX](docs/providers/gmx.md), [WEB.DE](docs/providers/web-de.md) | password, IMAP switched on |
| [Your own server](docs/providers/own-server.md) | server address and password |
| [About 240 more, from AT&T to Ziggo](docs/providers/others.md) | see the list |

## Privacy and security

Your mail stays on your computer and at your provider. What else Barre connects
to, and when, is listed in [Privacy](docs/privacy.md) and
[Security](docs/security.md).

## More

- [Screens and settings](docs/design.md)
- [Design spec](docs/superpowers/specs/2026-12-23-barre-design.md)
- [Releasing](docs/release.md)
- [Contributing](CONTRIBUTING.md) and [Code of Conduct](CODE_OF_CONDUCT.md)
- [Working on the code with agents](AGENTS.md)

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your choice.
