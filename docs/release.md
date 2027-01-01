# Releasing Barre

A release has one package per system and what installed copies read about them:

- Windows: `latest.json`, signed, for the updater of the installer
  ([Bach](https://usebach.app/docs/guides/automatic-updates)).
- macOS and Linux: `release.txt` with the checksums and `release.txt.minisig`.

One key signs both.

## Once

Run this in your copy of the repository on Windows:

```powershell
powershell -ExecutionPolicy Bypass -File packaging\update-key.ps1
```

It makes a [minisign](https://jedisct1.github.io/minisign/) key pair, commits the
public half as `packaging/update.pub` and says where to put the secret half on
GitHub: the secret `BARRE_UPDATE_SECRET_KEY` of the environment `release`. Require
yourself as reviewer there, so that nothing is signed without your click. Keep a
copy of the secret key: without it, no installed Barre takes an update again.

A build made before `update.pub` was committed never updates itself.

To bring your own sign-in clients, set the variables `BARRE_GOOGLE_CLIENT_ID` and
`BARRE_MICROSOFT_CLIENT_ID` and the secret `BARRE_GOOGLE_CLIENT_SECRET`, see
[Gmail](providers/gmail.md) and [Outlook](providers/outlook.md). A fork also sets
`BARRE_UPDATE_ADDRESS`, such as
`https://github.com/<owner>/<repository>/releases/latest/download`.

Windows and macOS warn about programs that nobody signed with a certificate of
theirs. With one for Windows, `packaging/build.ps1` calls the program in
`BARRE_SIGN` for each file that needs it.

## Test builds

The workflow "Packages" takes a new tag such as `v0.1.0-beta.2`, builds Barre for Windows,
macOS and Linux and publishes one pre-release with all files. Its text is in
`packaging/pre-release.md`. Installed copies of Barre do not see pre-releases. On Debian the package uses the release
tag with a tilde before the beta number, so that apt orders beta builds before the stable version.

## Each time

1. Raise `version` in `Cargo.toml`, commit, and push a tag such as `v0.2.0`.
2. Approve the job "sign" on the page of the workflow run. It builds, signs and
   publishes. Installed copies offer the new version within a day.

Without the secret the release stays a draft. Then download `release.txt` and the
installer into your copy of the repository and sign them in a Linux shell (WSL):

```sh
minisign -S -s <secret key> -m release.txt
packaging/feed.sh <secret key> barre-<version>-setup.exe
```

Add `release.txt.minisig` and `latest.json` to the draft and publish it. The notes
that GitHub writes are what "What's new" shows: edit them there.

## The icon

The icon is made in Icon Composer: open `packaging/icon/barre.icon`. After a change, export
it as "iOS, macOS", Default, 1024pt, turn the colors into sRGB and save it as
`packaging/icon/barre.png`.

`python3 packaging/icon/draw.py` then makes the icons of Windows and Linux. Up to 48 px it
draws them itself, with `GROUND` and `MARK` as the colors. `packaging/icon/mac.sh` compiles
the icon into `packaging/unix/Assets.car` and `barre.icns` and needs a Mac with Xcode 27.
Commit all of it.

## Who can update what

| Package | How |
| --- | --- |
| Windows installer | Downloaded in the background, installed when Barre ends or on "Restart". The task of the installer also updates while Barre is closed. |
| macOS app | Barre swaps the app. It has to be in a folder that it can write to, such as Applications. |
| Linux `.deb` | On "Restart" the system asks for the password and `apt` installs it. |
| Linux archive | Barre replaces its files. |
| A beta, a build by hand, no key or no package | "Barre X is out" with "Download", which opens the page of the release. |

On macOS a copy that was just dragged to Applications asks a Barre that still
runs to end, and moves the copy that the installer of beta 10 made to the Trash
(`crates/app/src/takeover.rs`).

A copy that was installed without updates needs the next installer by hand once.

To build on your own computer, run `packaging\build.ps1`. It needs
[Bach](https://github.com/usebach/bach) (`npm install -g @usebach/cli@0.12.0`) and
`cargo install cargo-about --version 0.9.3 --locked --features cli`.

`bach preview packaging\bach.toml` shows the window without installing anything,
and `--uninstall` the one for removing Barre. Both need a build in `dist\files`.
