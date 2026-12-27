#!/usr/bin/env bash
# Prints the Bach config to build or sign with: packaging/bach.toml, and with a key
# a copy of it that turns updates on. The same as packaging/build.ps1 does.
set -euo pipefail
cd "$(dirname "$0")/.."

key=${BARRE_UPDATE_KEY:-$(tail -n 1 packaging/update.pub)}
if [[ -z $key ]]; then
    echo packaging/bach.toml
    exit 0
fi
# The end of a public key of minisign is the key itself.
public=$(base64 -d <<<"$key" | tail -c 32 | od -An -tx1 | tr -d ' \n')
config=packaging/bach-updates.toml
{
    cat packaging/bach.toml
    printf '\n[updates]\n'
    if [[ -n ${BARRE_UPDATE_ADDRESS:-} ]]; then
        printf 'feed = "%s/latest.json"\ndownload_url = "%s/{file}"\n' \
            "${BARRE_UPDATE_ADDRESS%/}" "${BARRE_UPDATE_ADDRESS%/}"
    else
        printf 'github = "%s"\n' "${GITHUB_REPOSITORY:-leifiyoo/Barre}"
    fi
    printf 'public_key = "%s"\n' "$public"
} >"$config"
echo "$config"
