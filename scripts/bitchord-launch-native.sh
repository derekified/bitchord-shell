#!/usr/bin/env bash
set -euo pipefail

# Native Linux BitChord (Compose Desktop / JVM from TeamBitChord/BitChord).
# NOT Android / Waydroid. Install the aarch64 build as `bitchord` or set BITCHORD_NATIVE_BIN.

BIN="${BITCHORD_NATIVE_BIN:-/usr/bin/bitchord}"
LIB="${BITCHORD_LIBRARY_PATH:-/var/lib/bitchord/Music/Library}"

if [[ ! -x "$BIN" ]]; then
  echo "bitchord-launch-native: missing executable: $BIN" >&2
  echo "Install the Linux ARM build from BitChord (see docs/BITCHORD-NATIVE.md) or set BITCHORD_NATIVE_BIN." >&2
  exit 127
fi

export BITCHORD_LIBRARY_PATH="$LIB"
export BITCHORD_DATA_DIR="${BITCHORD_DATA_DIR:-/var/lib/bitchord/.local/share/bitchord}"

exec "$BIN" \
  --fullscreen \
  --kiosk \
  "$@"