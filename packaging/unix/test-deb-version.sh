#!/usr/bin/env bash
set -euo pipefail
tool=$(dirname "$0")/deb-version.sh
first=$(bash "$tool" 1.0.0 v1.0.0-beta.2)
next=$(bash "$tool" 1.0.0 v1.0.0-beta.10)
stable=$(bash "$tool" 1.0.0 v1.0.0)
[[ $stable == "$(bash "$tool" 1.0.0)" && $next == '1.0.0~beta.10' ]]
dpkg --compare-versions "$first" lt "$next"
dpkg --compare-versions "$next" lt "$stable"
if bash "$tool" 1.0.0 not-a-version >/dev/null 2>&1; then exit 1; fi
