#!/usr/bin/env bash
# Signs the update feed of the Windows installer: dist/latest.json, which the
# updater of the installer reads. It uses the same key as the list for macOS and
# Linux, in the form that Bach wants.
#   packaging/feed.sh <minisign secret key without a password> <installer>
set -euo pipefail
secret=$1
installer=$(realpath "$2")
cd "$(dirname "$0")/.."

# A secret key of minisign holds the 32 bytes that Bach calls the private key.
key=$(sed -n 2p "$secret" | base64 -d | tail -c +63 | head -c 32 | od -An -tx1 | tr -d ' \n')
# The public one is the end of the public key of minisign.
public=$(tail -n 1 packaging/update.pub | base64 -d | tail -c 32 | od -An -tx1 | tr -d ' \n')

# Bach wants to see the files of the config, although it reads only the installer.
mkdir -p dist/files
touch dist/files/barre.exe
config=packaging/bach-updates.toml
{
    cat packaging/bach.toml
    printf '\n[updates]\ngithub = "%s"\npublic_key = "%s"\n' "${GITHUB_REPOSITORY:-leifiyoo/Barre}" "$public"
} >"$config"
# Refuses a key that does not belong to the one in the installer.
BACH_FEED_KEY=$key bach feed "$installer" --config "$config"
