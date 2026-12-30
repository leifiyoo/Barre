#!/usr/bin/env bash
# A test build may have a separate release tag while Cargo stays at 1.0.0.
# Use Debian's ~ ordering: beta.2 < beta.10 < the final package.
set -euo pipefail
version=${2:-$1}
version=${version#v}
if [[ ! $version =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[A-Za-z0-9.]+)?$ ]]; then
    echo "Not a supported package version: $version" >&2
    exit 1
fi
printf '%s\n' "${version/-/\~}"
