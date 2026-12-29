#!/usr/bin/env bash
# Force-restart BitChord shell after upgrade/install (root).
set -euo pipefail


DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
STOP="$DIR/bitchord-stop-all.sh"
[[ -x "$STOP" ]] || STOP=/usr/local/bin/bitchord-stop-all.sh
# shellcheck source=bitchord-stop-all.sh
source "$STOP"

systemctl daemon-reload
systemctl reset-failed bitchord-shell.service 2>/dev/null || true

systemctl enable bitchord-sync.service 2>/dev/null || true
systemctl enable bitchord-shell.service 2>/dev/null || true

echo "Starting bitchord-shell (force)..."
systemctl restart bitchord-shell.service
systemctl restart bitchord-sync.service 2>/dev/null || true

sleep 2
systemctl --no-pager --full status bitchord-shell.service 2>/dev/null || true