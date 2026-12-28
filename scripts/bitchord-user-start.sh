#!/usr/bin/env bash
# Start BitChord user unit from SSH (when phone UI session is active).
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=bitchord-user-session.sh
source "$SCRIPT_DIR/bitchord-user-session.sh"

if bitchord_user_systemctl start bitchord-shell-user.service; then
  echo "bitchord-shell-user.service started."
  exit 0
fi

echo "Could not reach user systemd (unlock the phone UI first, or log out/in after enable-bitchord-default-shell.sh)." >&2
bitchord_print_user_systemctl_hint >&2
exit 1