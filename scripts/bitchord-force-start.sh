#!/usr/bin/env bash
# Force-restart BitChord player + shell after upgrade/install (root).
set -euo pipefail

SKIP_PLAYER="${BITCHORD_SKIP_PLAYER:-0}"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
STOP="$DIR/bitchord-stop-all.sh"
[[ -x "$STOP" ]] || STOP=/usr/local/bin/bitchord-stop-all.sh
# shellcheck source=bitchord-stop-all.sh
source "$STOP"

systemctl daemon-reload
systemctl reset-failed bitchord-shell.service 2>/dev/null || true
systemctl reset-failed bitchord-player.service 2>/dev/null || true

systemctl enable bitchord-sync.service 2>/dev/null || true
systemctl enable bitchord-shell.service 2>/dev/null || true

if [[ "$SKIP_PLAYER" != "1" ]]; then
  systemctl enable bitchord-player.service 2>/dev/null || true
  echo "Starting bitchord-player (force)..."
  systemctl restart bitchord-player.service
fi

echo "Starting bitchord-shell (force)..."
systemctl restart bitchord-shell.service
systemctl restart bitchord-sync.service 2>/dev/null || true

sleep 2
systemctl --no-pager --full status bitchord-player.service bitchord-shell.service 2>/dev/null || \
  systemctl --no-pager --full status bitchord-shell.service 2>/dev/null || true