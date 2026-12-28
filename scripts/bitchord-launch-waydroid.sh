#!/usr/bin/env bash
set -euo pipefail
PKG="${WAYDROID_APP:-com.music.bitchord}"
waydroid show-fullscreen-ui 2>/dev/null || true
waydroid app launch "$PKG"