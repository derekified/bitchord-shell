#!/usr/bin/env bash
# Extract iOS 27 theme .deb: status/settings PNGs, SF Pro fonts, manifest.json for the shell.
set -euo pipefail
DEB="${1:?usage: extract-deb-assets.sh package.deb [output-dir]}"
OUT="${2:-$(pwd)/assets/theme}"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

mkdir -p "$OUT/icons" "$OUT/fonts"
cp "$DEB" "$WORK/pkg.deb"
( cd "$WORK" && ar x pkg.deb && tar -xf data.tar.* 2>/dev/null || tar -xf data.tar.xz 2>/dev/null || tar -xf data.tar.gz )

echo "==> Copy PNG assets"
find "$WORK" -type f \( -iname '*.png' -o -iname '*.webp' \) | while read -r f; do
  base=$(basename "$f")
  # skip huge sheets if any (>4MB)
  if [[ "$(stat -c%s "$f" 2>/dev/null || echo 0)" -gt 4194304 ]]; then
    continue
  fi
  dest="$OUT/icons/$base"
  if [[ ! -f "$dest" ]]; then
    cp "$f" "$dest"
  fi
done

echo "==> Copy fonts (SF Pro / SF Compact / SF Symbols where present)"
find "$WORK" -type f \( \
  -iname '*.otf' -o -iname '*.ttf' -o -iname '*.ttc' \
\) | while read -r f; do
  base=$(basename "$f")
  if [[ "$base" == *"@"* ]]; then
    continue
  fi
  cp -f "$f" "$OUT/fonts/$base"
done

# Fontconfig snippet so SDL/fontdue resolve SF Pro on device
install -Dm644 /dev/stdin "$OUT/fonts/README.txt" <<'TXT'
Install extracted fonts on the phone:
  sudo cp fonts/*.otf /usr/share/bitchord-shell/fonts/
  fc-cache -f
Or set BITCHORD_FONT_PATH=/usr/share/bitchord-shell/fonts/SF-Pro-Text-Regular.otf
TXT

echo "==> Build manifest.json"
python3 - "$OUT" <<'PY'
import json, os, re, sys
out = sys.argv[1]
icons_dir = os.path.join(out, "icons")
entries = {}
files = sorted(os.listdir(icons_dir)) if os.path.isdir(icons_dir) else []

def pick(key, patterns, exclude=()):
    if key in entries:
        return
    for name in files:
        low = name.lower()
        if any(x in low for x in exclude):
            continue
        for pat in patterns:
            if re.search(pat, low):
                entries[key] = f"icons/{name}"
                return

rules = [
    ("wifi", (r"wifi|wlan|wi-fi",)),
    ("cellular", (r"cell|cellular|signal|antenna|mobile.?data",), ("wifi",)),
    ("battery", (r"batt|battery",)),
    ("bluetooth", (r"bluetooth|bluetoothon|bt[\._-]",)),
    ("wifi.settings", (r"wifi.*settings|settings.*wifi",)),
    ("bluetooth.settings", (r"bluetooth.*settings|settings.*bluetooth",)),
    ("chevron.left", (r"chevron.*left|left.*chevron|back|arrow.?left",)),
    ("chevron.right", (r"chevron.*right|right.*chevron|arrow.?right|disclosure",)),
    ("checkmark", (r"checkmark|check.?mark|tick|done",)),
    ("lock", (r"lock|padlock|secure",), ("unlock",)),
    ("info", (r"info|information",)),
    ("gear", (r"gear|settings|preferences",)),
    ("sf.wifi", (r"sf.*wifi",)),
    ("sf.bluetooth", (r"sf.*bluetooth",)),
]

for item in rules:
    key = item[0]
    patterns = item[1]
    ex = item[2] if len(item) > 2 else ()
    pick(key, patterns, ex)

fonts_dir = os.path.join(out, "fonts")
font_files = sorted(os.listdir(fonts_dir)) if os.path.isdir(fonts_dir) else []
sf_text = None
sf_display = None
for name in font_files:
    low = name.lower()
    if "sf" in low and "pro" in low and "text" in low and "regular" in low:
        sf_text = f"fonts/{name}"
    if "sf" in low and "pro" in low and "display" in low and "regular" in low:
        sf_display = f"fonts/{name}"
if not sf_text:
    for name in font_files:
        if re.search(r"sf.*pro.*text", name, re.I):
            sf_text = f"fonts/{name}"
            break
if not sf_display:
    for name in font_files:
        if re.search(r"sf.*pro.*display", name, re.I):
            sf_display = f"fonts/{name}"
            break

manifest = {
    "source": "extract-deb-assets.sh",
    "icons": entries,
    "fonts": {
        "sf_pro_text_regular": sf_text,
        "sf_pro_display_regular": sf_display,
    },
}
with open(os.path.join(out, "manifest.json"), "w") as f:
    json.dump(manifest, f, indent=2)

print(json.dumps(manifest, indent=2))
print(f"\nTheme assets in {out}")
print(f"  icons: {len(files)} files, mapped {len(entries)} keys")
print(f"  fonts: {len(font_files)} files")
PY

# Back-compat symlinks for status bar env
mkdir -p "$OUT/status-icons"
for key in wifi cellular battery; do
  p=$(python3 -c "import json; m=json.load(open('$OUT/manifest.json')); print(m.get('icons',{}).get('$key',''))")
  if [[ -n "$p" && -f "$OUT/$p" ]]; then
    cp -f "$OUT/$p" "$OUT/status-icons/$key.png"
  fi
done

echo "Set:"
echo "  export BITCHORD_ICON_DIR=$OUT"
echo "  export BITCHORD_STATUS_ICONS=$OUT/status-icons"
if [[ -f "$OUT/fonts/"*".otf" ]] 2>/dev/null; then
  f=$(ls "$OUT/fonts/"*.otf 2>/dev/null | head -1)
  echo "  export BITCHORD_FONT_PATH=$f"
fi