# Releasing Barre

A release has three files that Barre reads (`barre-<version>-setup.exe`,
`release.txt`, `release.txt.minisig`) and `licenses.txt` for people.

## Once

1. Make a key pair with [minisign](https://jedisct1.github.io/minisign/). It has to
   be an Ed25519 key. Keep the secret half off GitHub, with a copy in a safe place:
   without it, no installed Barre takes an update again.
2. Set these variables of the GitHub repository:
   - `BARRE_UPDATE_KEY`: the second line of the public key file
   - `BARRE_UPDATE_ADDRESS`:
     `https://github.com/<owner>/<repository>/releases/latest/download`
   - `BARRE_GOOGLE_CLIENT_ID`, `BARRE_MICROSOFT_CLIENT_ID` and the secret
     `BARRE_GOOGLE_CLIENT_SECRET`, if the build should bring its own clients:
     see [Gmail](providers/gmail.md) and [Outlook](providers/outlook.md)
3. Get a certificate for code signing. Without one, Windows warns everyone who
   starts the installer. `packaging/build.ps1` calls the program in `BARRE_SIGN`
   for each file that needs it.

## Test builds

The workflow "Packages" takes a new tag such as `v0.1.0-beta.2`, builds Barre for Windows,
macOS and Linux and publishes one pre-release with all files. Its text is in
`packaging/pre-release.md`. Installed copies of Barre do not see pre-releases.

## Each time

1. Raise `version` in `Cargo.toml`, commit, and push a tag such as `v0.2.0`. The
   workflow builds the installer and puts it into a draft.
2. Install it on a clean Windows. Start it, update from the version before, and
   uninstall it once with and once without the mail.
3. Download `release.txt`, compare its checksum with the installer, and sign it:
   `minisign -S -s <secret key> -m release.txt`.
4. Add `release.txt.minisig` to the draft and publish it.

To build on your own computer, run `packaging\build.ps1`. It needs
[Bach](https://github.com/usebach/bach) (`npm install -g @usebach/cli@0.11.5`) and
`cargo install cargo-about --version 0.9.3 --locked --features cli`.

`bach preview packaging\bach.toml` shows the window without installing anything,
and `--uninstall` the one for removing Barre. Both need a build in `dist\files`.
