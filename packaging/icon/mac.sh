#!/usr/bin/env bash
# Compiles barre.icon for macOS into packaging/unix. Commit the result, so that a build of
# Barre needs no Xcode. Needs Xcode 27 or newer, for the refraction of the glass.
set -euo pipefail
cd "$(dirname "$0")"

made=$(mktemp -d)
trap 'rm -rf "$made"' EXIT
xcrun actool barre.icon --compile "$made" --app-icon barre --platform macosx \
    --target-device mac --minimum-deployment-target 13.0 --development-region en \
    --enable-on-demand-resources NO --output-partial-info-plist "$made/part.plist" \
    --output-format human-readable-text --errors --warnings
# Assets.car is what macOS 26 draws with its own shape and light. Older ones take the other.
cp "$made/Assets.car" "$made/barre.icns" ../unix/
