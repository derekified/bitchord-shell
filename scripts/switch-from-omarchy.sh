#!/usr/bin/env bash
# Replace Omarchy mobile shell with BitChord chrome (+ optional player).
# Run as your login user (tablet); uses sudo for systemd units.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
STOP="$SCRIPT_DIR/stop-omarchy-shell.sh"
[[ -x "$STOP" ]] || STOP=/usr/local/bin/stop-omarchy-shell.sh

if [[ "$(id -u)" -eq 0 ]]; then
  echo "Run as tablet (or your GUI user), not root." >&2
  exit 1
fi

"$STOP"

if [[ -x "$SCRIPT_DIR/enable-bitchord-default-shell.sh" ]]; then
  echo "==> Install login hook (stub omarchy-launch-shell → BitChord)"
  "$SCRIPT_DIR/enable-bitchord-default-shell.sh"
elif [[ -x /usr/local/bin/enable-bitchord-default-shell.sh ]]; then
  /usr/local/bin/enable-bitchord-default-shell.sh
fi

echo "==> Start BitChord"
if [[ -x /usr/local/bin/bitchord-force-start.sh ]]; then
  sudo BITCHORD_SESSION_USER="$(id -un)" BITCHORD_REWRITE_PLAYER_ENV=1 \
    /usr/local/bin/bitchord-force-start.sh
else
  echo "BitChord not installed yet. From ~/bitchord-shell run: ./scripts/setup-phone.sh" >&2
  exit 1
fi

echo
echo "Omarchy shell is off; bitchord-shell should be on top of Hyprland."
echo "If Omarchy comes back, its launcher respawned — run this script again or see docs/OMARCHY-MOBILE.md"