#!/usr/bin/env bash
# Run on the phone (SSH): ./scripts/bitchord-doctor.sh
set -euo pipefail

echo "=== BitChord shell doctor ==="
echo

if [[ -f /etc/bitchord/player.env ]]; then
  echo "--- /etc/bitchord/player.env ---"
  grep -v '^#' /etc/bitchord/player.env | grep -v '^$' || true
else
  echo "MISSING /etc/bitchord/player.env"
fi
echo

echo "--- Binaries ---"
for b in /usr/bin/bitchord-shell /usr/bin/bitchord; do
  if [[ -x "$b" ]]; then
    file "$b"
  else
    echo "missing or not executable: $b"
  fi
done
echo

echo "--- Wayland sockets ---"
found=0
for d in /run/user/*/; do
  [[ -d "$d" ]] || continue
  for w in "$d"wayland-*; do
    [[ -S "$w" ]] || continue
    echo "  $w"
    found=1
  done
done
[[ "$found" -eq 1 ]] || echo "  (none — log into graphical session on the phone)"
echo

echo "--- systemd ---"
systemctl is-enabled bitchord-shell.service 2>/dev/null || echo "bitchord-shell not enabled"
systemctl is-active bitchord-shell.service 2>/dev/null || echo "bitchord-shell not active"
systemctl is-active bitchord-player.service 2>/dev/null || echo "bitchord-player not active (ok if SKIP_PLAYER install)"
echo

echo "--- Recent logs (shell) ---"
journalctl -u bitchord-shell.service -n 15 --no-pager 2>/dev/null || true
echo

echo "--- Recent logs (player) ---"
journalctl -u bitchord-player.service -n 15 --no-pager 2>/dev/null || true
echo

echo "Fix checklist:"
echo "  1. Phone logged into Wayland session (not SSH-only multi-user)."
echo "  2. BITCHORD_SESSION_USER in player.env = that login name (id -un on console)."
echo "  3. sudo systemctl restart bitchord-player bitchord-shell"
echo "  4. journalctl -u bitchord-shell -f"