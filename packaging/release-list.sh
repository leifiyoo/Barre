#!/usr/bin/env bash
# Prints the list that Barre reads for a release: the version and, for every
# package in a folder, its name and checksum. See crates/core/src/update/release.rs.
#   packaging/release-list.sh 0.2.0 dist >dist/release.txt
set -euo pipefail
version=$1
cd "$2"
echo "version $version"
for name in "barre-$version-setup.exe" "barre-$version-macos-arm64.dmg" \
    "barre-$version-linux-amd64.deb" "barre-$version-linux-x86_64.tar.gz"; do
    [[ -f $name ]] || { echo "$name is missing." >&2; exit 1; }
    sum=$(sha256sum "$name")
    printf 'file %s\nsha256 %s\n' "$name" "${sum%% *}"
done
