#!/usr/bin/env bash
# Signs the update feed of the installers for Windows and macOS: dist/latest.json,
# which their updater reads. It uses the same key as the list for Linux, in the
# form that Bach wants.
#   packaging/feed.sh <minisign secret key without a password> <setup.exe> <mac.dmg>
set -euo pipefail
secret=$1
windows=$(realpath "$2")
mac=$(realpath "$3")
cd "$(dirname "$0")/.."

# A secret key of minisign holds the 32 bytes that Bach calls the private key.
key=$(sed -n 2p "$secret" | base64 -d | tail -c +63 | head -c 32 | od -An -tx1 | tr -d ' \n')

# Bach wants to see the files of the config, although it reads only the installers.
mkdir -p dist/files dist/mac/Barre.app/Contents/MacOS
touch dist/files/barre.exe dist/mac/Barre.app/Contents/MacOS/barre
chmod +x dist/mac/Barre.app/Contents/MacOS/barre
config=$(./packaging/bach-config.sh)
# Refuses a key that does not belong to the one in the installers.
BACH_FEED_KEY=$key bach feed "$windows" --macos "$mac" --config "$config"
