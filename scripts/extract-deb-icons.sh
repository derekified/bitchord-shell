#!/usr/bin/env bash
# Back-compat wrapper — full theme extract (icons + SF Pro + manifest).
set -euo pipefail
DEB="${1:?usage: extract-deb-icons.sh package.deb [output-dir]}"
OUT="${2:-$(pwd)/assets/theme}"
ROOT="$(cd "$(dirname "$0")" && pwd)"
exec "$ROOT/extract-deb-assets.sh" "$DEB" "$OUT"