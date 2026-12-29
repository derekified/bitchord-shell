#!/usr/bin/env bash
set -euo pipefail
DIR="$(cd "$(dirname "$0")" && pwd)"
for s in "$DIR/extract-deb-assets.sh" "$DIR/bitchord-extract-deb-assets.sh"; do
  [[ -f "$s" ]] && exec bash "$s" "$@"
done
echo "extract-deb-assets.sh not found" >&2
exit 1
