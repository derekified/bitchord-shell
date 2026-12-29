#!/usr/bin/env bash
# Extract icons and fonts from an iOS theme .deb for bitchord-shell.
set -euo pipefail
DEB="${1:?usage: extract-deb-assets.sh theme.deb [output-dir]}"
OUT="${2:-/usr/share/bitchord-shell/theme}"
[[ -f "$DEB" ]] || { echo "No such file: $DEB" >&2; exit 1; }

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/root"
if command -v dpkg-deb >/dev/null; then
  dpkg-deb -x "$DEB" "$WORK/root"
else
  bsdtar -xf "$DEB" -C "$WORK"
  data="$(find "$WORK" -maxdepth 1 -name 'data.tar*' | head -1)"
  [[ -n "$data" ]] || { echo "Not a .deb archive: $DEB" >&2; exit 1; }
  bsdtar -xf "$data" -C "$WORK/root"
fi

rm -rf "$OUT/icons" "$OUT/fonts"
mkdir -p "$OUT/icons" "$OUT/fonts"
(cd "$WORK/root" && find . -type f -iname '*.png' -print0 | while IFS= read -r -d '' f; do
  install -Dm644 "$f" "$OUT/icons/${f#./}"
done)
find "$WORK/root" -type f \( -iname '*.otf' -o -iname '*.ttf' \) -exec install -m644 {} "$OUT/fonts/" \;
chmod -R a+rX "$OUT"
echo "Extracted $(find "$OUT/icons" -type f | wc -l) icons and $(find "$OUT/fonts" -type f | wc -l) fonts into $OUT"
