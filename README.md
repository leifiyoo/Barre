<p align="center">
  <img src="docs/images/icon.png" width="96" alt="">
</p>

<h1 align="center">Barre</h1>

<p align="center">
  A desktop mail app for Windows, macOS and Linux.<br>
  Your mail goes straight from your provider to your computer.
</p>

<p align="center">
  <a href="https://github.com/leifiyoo/Barre/releases"><b>Download</b></a> ·
  <a href="https://leifiyoo.github.io/Barre/en/">Website</a> ·
  <a href="docs/privacy.md">Privacy</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/mail-dark.png">
  <img alt="Barre with an open message. The mail is invented." src="docs/images/mail-light.png">
</picture>

## What you get

- All your accounts in one inbox.
- Your mail stored encrypted on your computer. Lock it with a passphrase if you like.
- Remote images are held back and tracking is cut from links.
- Send later, undo send, reminders, filters and snippets.
- Unsubscribe from newsletters on one page.
- `Ctrl K` to find anything.
- 18 languages.
- AI summaries and writing help, only if you connect a service yourself.

There is no Barre account and no Barre mail server. Barre counts users only if you say yes,
with no address and nothing about your mail. [Privacy](docs/privacy.md) lists every
connection it makes.

## Status

Barre is young. The builds are test versions and nobody has signed them, so Windows and
macOS ask before the first start. On a Mac, open it once, then allow it under
System Settings, Privacy and Security. It has not been audited and has no end-to-end
encryption yet.

## Add your account

Type your address and Barre shows what to do.

| Provider | You need |
| --- | --- |
| [Gmail](docs/providers/gmail.md) | an app password |
| [iCloud](docs/providers/icloud.md) | an app-specific password |
| [Yahoo and AOL](docs/providers/yahoo.md) | an app password |
| [Outlook and Microsoft 365](docs/providers/outlook.md) | your own client ID, free |
| [GMX](docs/providers/gmx.md), [WEB.DE](docs/providers/web-de.md) | your password, with IMAP on |
| [Your own server](docs/providers/own-server.md) | its address and your password |
| [About 240 more](docs/providers/others.md) | see the list |

## Build it

Barre is written in Rust with [GPUI](https://crates.io/crates/gpui). Get
[Rust](https://rustup.rs) first; the repository picks version 1.100.1 by itself.

```sh
git clone https://github.com/leifiyoo/Barre
cd Barre
```

**Windows** also needs the Visual Studio C++ build tools and
[Strawberry Perl](https://strawberryperl.com).

```powershell
$env:OPENSSL_SRC_PERL = "C:\Strawberry\perl\bin\perl.exe"
cargo build --release -p barre -p barre-worker
cargo run --release -p barre
```

**macOS and Linux** also need Perl and Python 3, on a Mac the Xcode command line tools,
and on Ubuntu these libraries:

```sh
sudo apt install build-essential libxkbcommon-dev libxkbcommon-x11-dev \
  libwayland-dev libx11-xcb-dev libxcb1-dev libasound2-dev libfontconfig-dev \
  libfreetype-dev
cargo install cargo-about --version 0.9.3 --locked --features cli
./packaging/unix/build.sh
```

The package lands in `dist/`. Add `-- --demo` to `cargo run` to look around with
invented mail. For a Windows installer see [Releasing](docs/release.md).

## More

- [Security](docs/security.md)
- [Screens and settings](docs/design.md)
- [Contributing](CONTRIBUTING.md) and [Code of Conduct](CODE_OF_CONDUCT.md)
- [Working on the code with agents](AGENTS.md)

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your choice.
