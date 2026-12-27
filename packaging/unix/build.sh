#!/usr/bin/env bash
# Builds a .deb and a .tar.gz on Linux, or the installer of Bach in a .dmg on
# macOS (npm install --global @usebach/cli@0.12.0), into dist/.
# The variables of packaging/build.ps1 for sign-in clients work here as well.
set -euo pipefail
cd "$(dirname "$0")/../.."

cargo build --release --locked -p barre -p barre-worker
version=$(cargo metadata --no-deps --format-version 1 |
    python3 -c 'import json,sys; print(next(p["version"] for p in json.load(sys.stdin)["packages"] if p["name"] == "barre"))')
from=${CARGO_TARGET_DIR:-target}/release
dist=$PWD/dist
work=$dist/work
rm -rf "$work"
mkdir -p "$work"

licenses=$work/licenses.txt
cargo about generate --locked --fail --workspace -c packaging/about.toml -o "$licenses" packaging/licenses.hbs
# The tool does not see the C code inside of these two.
for part in "sqlcipher-src sqlcipher/LICENSE-sqlcipher SQLCipher" "openssl-src openssl/LICENSE.txt OpenSSL"; do
    read -r crate file name <<<"$part"
    folder=$(cargo metadata --locked --format-version 1 |
        python3 -c 'import json,os,sys; print(next(os.path.dirname(p["manifest_path"]) for p in json.load(sys.stdin)["packages"] if p["name"] == sys.argv[1]))' "$crate")
    { printf '\n%s\n%s\n\n' "$(printf '=%.0s' {1..80})" "$name"; cat "$folder/$file"; } >>"$licenses"
done

if [[ $(uname) == Darwin ]]; then
    # Bach installs what lies in this folder, see packaging/bach.toml.
    rm -rf "$dist/mac"
    app=$dist/mac/Barre.app/Contents
    mkdir -p "$app/MacOS" "$app/Resources"
    cp "$from/barre" "$from/barre-worker" "$app/MacOS/"
    cp "$licenses" packaging/unix/Assets.car packaging/unix/barre.icns "$app/Resources/"
    sed "s/VERSION/$version/g" packaging/unix/Info.plist >"$app/Info.plist"
    # Signed for nobody in particular: macOS on Apple chips runs nothing unsigned.
    codesign --force --sign - "$app/MacOS/barre-worker"
    codesign --force --sign - "$dist/mac/Barre.app"
    # With a key the installed Barre updates itself, as on Windows.
    config=$(./packaging/bach-config.sh)
    dmg=$dist/barre-$version-macos-$(uname -m).dmg
    bach build --strict --platform macos --app-version "$version" --out "$dmg" "$config"
    bach verify "$dmg"
    rm -rf "$dist/mac" "$dist/latest.json"
else
    root=$work/deb
    install -Dm755 "$from/barre" "$root/usr/lib/barre/barre"
    install -Dm755 "$from/barre-worker" "$root/usr/lib/barre/barre-worker"
    strip "$root/usr/lib/barre/barre" "$root/usr/lib/barre/barre-worker"
    mkdir -p "$root/usr/bin" "$root/DEBIAN"
    ln -s ../lib/barre/barre "$root/usr/bin/barre"
    install -Dm644 packaging/unix/barre.desktop "$root/usr/share/applications/barre.desktop"
    for size in 48 256 512; do
        install -Dm644 packaging/unix/barre-$size.png "$root/usr/share/icons/hicolor/${size}x$size/apps/barre.png"
    done
    install -Dm644 "$licenses" "$root/usr/share/doc/barre/licenses.txt"
    cat >"$root/DEBIAN/control" <<CONTROL
Package: barre
Version: $version
Section: mail
Priority: optional
Architecture: $(dpkg --print-architecture)
Maintainer: Leif Weber <250759920+leifiyoo@users.noreply.github.com>
Depends: libc6, libasound2t64 | libasound2, libfontconfig1, libfreetype6, libxkbcommon0, libxkbcommon-x11-0, libwayland-client0, libx11-6, libx11-xcb1, libxcb1, libvulkan1, mesa-vulkan-drivers | vulkan-icd, fonts-liberation
Recommends: gnome-keyring | kwalletmanager, fonts-noto-color-emoji, fonts-noto-cjk, zenity, xdg-utils, hunspell-de-de, hunspell-en-us
Description: Mail that stays on your computer
CONTROL
    dpkg-deb --root-owner-group --build "$root" "$dist/barre-$version-linux-$(dpkg --print-architecture).deb"
    # For every other Linux: unpack and start bin/barre.
    plain=$work/barre-$version
    cp -r "$root/usr" "$plain"
    tar -C "$work" -czf "$dist/barre-$version-linux-$(uname -m).tar.gz" "barre-$version"
fi
rm -rf "$work"
ls -l "$dist"
