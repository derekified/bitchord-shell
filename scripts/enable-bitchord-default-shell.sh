#!/usr/bin/env bash
# Make BitChord the phone shell on login (Omarchy/Omamobile). Safe over SSH.
set -euo pipefail

if [[ "$(id -u)" -eq 0 ]]; then
  echo "Run as your login user (e.g. tablet), not sudo." >&2
  exit 1
fi

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=bitchord-user-session.sh
source "$SCRIPT_DIR/bitchord-user-session.sh"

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

bitchord_user_unit_enable_offline bitchord-shell-user.service graphical-session.target

if bitchord_user_systemctl daemon-reload && bitchord_user_systemctl enable bitchord-shell-user.service; then
  echo "Registered bitchord-shell-user.service with your user systemd."
else
  echo "Installed login hook offline (no D-Bus in this shell — normal over SSH)."
fi

mkdir -p "$HOME/.local/state/bitchord"
date >"$HOME/.local/state/bitchord/omarchy-replaced"

echo
echo "Installed:"
echo "  $HOME/.local/bin/omarchy-launch-shell"
echo "  ~/.config/systemd/user/graphical-session.target.wants/bitchord-shell-user.service"
echo
echo "Log out and back in on the phone (or reboot) so Hyprland runs the stub."

if bitchord_graphical_session_active; then
  if bitchord_user_systemctl start bitchord-shell-user.service; then
    echo "Started bitchord-shell-user.service."
  else
  echo "Could not start user unit from this shell."
  bitchord_print_user_systemctl_hint
  fi
else
  echo "No Wayland session visible from here — start BitChord after you unlock the display."
fi

echo
echo "Undo: rm ~/.local/bin/omarchy-launch-shell"
echo "      rm ~/.config/systemd/user/graphical-session.target.wants/bitchord-shell-user.service"