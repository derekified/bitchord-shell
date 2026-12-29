#!/usr/bin/env bash
# Download the SF Pro Display fonts shipped with TeamBitChord/BitChord (they include SF Symbols).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="${1:-$ROOT/assets/fonts}"
BASE="${BITCHORD_FONT_URL:-https://raw.githubusercontent.com/TeamBitChord/BitChord/7709344e7a1210945693155a7d61649e04b7bb0e/app/src/main/res/font}"
mkdir -p "$OUT"
for w in regular medium semibold bold; do
  f="sf_pro_display_$w.otf"
  [[ -s "$OUT/$f" ]] && continue
  echo "==> $f"
  if command -v curl >/dev/null; then
    curl -fsSL --retry 3 -o "$OUT/$f.part" "$BASE/$f"
  else
    wget -q -O "$OUT/$f.part" "$BASE/$f"
  fi
  mv "$OUT/$f.part" "$OUT/$f"
done
echo "Fonts ready in $OUT"
