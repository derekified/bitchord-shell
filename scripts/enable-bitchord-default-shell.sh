#!/usr/bin/env bash
# Make BitChord the phone shell on login (Omarchy/Omamobile).
# Installs ~/.local/bin/omarchy-launch-shell stub + user systemd unit.
# Run as GUI user (tablet), not root.
set -euo pipefail

if [[ "$(id -u)" -eq 0 ]]; then
  echo "Run as your login user (e.g. tablet), not sudo." >&2
  exit 1
fi

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
STUB_SRC="$SCRIPT_DIR/omarchy-launch-shell-stub"
[[ -f "$STUB_SRC" ]] || STUB_SRC=/usr/local/bin/omarchy-launch-shell-stub

mkdir -p "$HOME/.local/bin"
install -Dm755 "$STUB_SRC" "$HOME/.local/bin/omarchy-launch-shell"

mkdir -p "$HOME/.config/systemd/user"
cat >"$HOME/.config/systemd/user/bitchord-shell-user.service" <<'UNIT'
[Unit]
Description=BitChord shell (after login)
After=graphical-session.target
PartOf=graphical-session.target

[Service]
Type=simple
EnvironmentFile=-/etc/bitchord/player.env
ExecStartPre=/usr/local/bin/stop-omarchy-shell.sh
ExecStart=/usr/local/bin/bitchord-shell-launch.sh
Restart=on-failure
RestartSec=2

[Install]
WantedBy=graphical-session.target
UNIT

systemctl --user daemon-reload
systemctl --user enable bitchord-shell-user.service

# Mark so re-runs are idempotent
mkdir -p "$HOME/.local/state/bitchord"
date >"$HOME/.local/state/bitchord/omarchy-replaced"

echo "Installed:"
echo "  $HOME/.local/bin/omarchy-launch-shell  → BitChord launcher stub"
echo "  bitchord-shell-user.service (user)    → enabled at graphical-session"
echo
echo "Log out and back in (or reboot). Omarchy autostart will launch BitChord instead of Quickshell."
echo "To undo: rm ~/.local/bin/omarchy-launch-shell && systemctl --user disable --now bitchord-shell-user.service"