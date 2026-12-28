#!/usr/bin/env bash
# Extract status-bar PNGs from an iOS 27 Solid-Glass (or similar) .deb theme package.
set -euo pipefail
DEB="${1:?usage: extract-deb-icons.sh package.deb [output-dir]}"
OUT="${2:-$(pwd)/assets/status-icons}"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

mkdir -p "$OUT"
cp "$DEB" "$WORK/pkg.deb"
( cd "$WORK" && ar x pkg.deb && tar -xf data.tar.* )

# Common payload roots from LSPOSed / icon theme packages
ROOT="$WORK"
for base in \
  "$WORK/usr/share/icons/ios27" \
  "$WORK/var/jb/Library/Themes" \
  "$WORK/Library/Themes"; do
  if [[ -d "$base" ]]; then
    ROOT="$base"
    break
  fi
done

find "$WORK" -type f \( -iname '*wifi*.png' -o -iname '*cellular*.png' -o -iname '*battery*.png' \) | while read -r f; do
  base=$(basename "$f" | tr '[:upper:]' '[:lower:]')
  if [[ "$base" == *wifi* ]]; then cp "$f" "$OUT/wifi.png"; fi
  if [[ "$base" == *cell* ]] || [[ "$base" == *signal* ]]; then cp "$f" "$OUT/cellular.png"; fi
  if [[ "$base" == *batt* ]]; then cp "$f" "$OUT/battery.png"; fi
done

echo "Icons in $OUT (set BITCHORD_STATUS_ICONS=$OUT)"
ls -la "$OUT" || true