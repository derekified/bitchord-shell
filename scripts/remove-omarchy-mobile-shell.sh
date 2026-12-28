#!/usr/bin/env bash
# Disable Omarchy / Omamobile **Quickshell UI** only. Keeps Omarchy Mobile OS (Hyprland, modem, …).
# Does NOT remove omamobile-shell or other phone packages.
#
#   ./scripts/remove-omarchy-mobile-shell.sh
set -euo pipefail

if [[ "$(id -u)" -eq 0 ]]; then
  echo "Run as tablet (your GUI user), not sudo." >&2
  exit 1
fi

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
# shellcheck source=bitchord-user-session.sh
source "$SCRIPT_DIR/bitchord-user-session.sh"

LAUNCH_STUB="$SCRIPT_DIR/omarchy-launch-shell-stub"
RESTART_STUB="$SCRIPT_DIR/omarchy-restart-shell-stub"
[[ -f "$LAUNCH_STUB" ]] || LAUNCH_STUB=/usr/local/bin/omarchy-launch-shell-stub
[[ -f "$RESTART_STUB" ]] || RESTART_STUB=/usr/local/bin/omarchy-restart-shell-stub

echo "==> BitChord replaces Omarchy Quickshell (OS packages stay installed)"
echo

mkdir -p "$HOME/.local/bin" "$HOME/.config/environment.d"
install -Dm755 "$LAUNCH_STUB" "$HOME/.local/bin/omarchy-launch-shell"
install -Dm755 "$RESTART_STUB" "$HOME/.local/bin/omarchy-restart-shell"

cat >"$HOME/.config/environment.d/99-bitchord-before-omarchy.conf" <<ENV
# Prefer BitChord stubs over /usr/bin/omarchy-launch-shell (Omarchy Mobile).
PATH=$HOME/.local/bin:/usr/local/bin:\${PATH}
ENV

echo "==> User stubs + PATH hook (~/.config/environment.d/99-bitchord-before-omarchy.conf)"

if command -v sudo >/dev/null; then
  echo "==> System-wide launcher stubs (/usr/local/bin, needs sudo)"
  sudo install -Dm755 "$LAUNCH_STUB" /usr/local/bin/omarchy-launch-shell
  sudo install -Dm755 "$RESTART_STUB" /usr/local/bin/omarchy-restart-shell
fi

"$SCRIPT_DIR/enable-bitchord-default-shell.sh"

mkdir -p "$HOME/.local/state/bitchord"
date >"$HOME/.local/state/bitchord/omarchy-mobile-shell-removed"

echo
echo "==> Stop running Quickshell now"
"$SCRIPT_DIR/stop-omarchy-shell.sh" || true

if command -v sudo >/dev/null && [[ -x /usr/local/bin/bitchord-force-start.sh ]]; then
  echo "==> Start BitChord (system units)"
  sudo BITCHORD_SESSION_USER="$(id -un)" BITCHORD_REWRITE_PLAYER_ENV=1 \
    /usr/local/bin/bitchord-force-start.sh || true
fi

cat <<'MSG'

Omarchy Mobile **shell UI** is disabled for this user; BitChord is the launcher.

What changed:
  • ~/.local/bin/omarchy-launch-shell  → bitchord-shell-launch
  • ~/.local/bin/omarchy-restart-shell → bitchord-shell-launch
  • /usr/local/bin/omarchy-launch-shell (if sudo ok)
  • graphical-session → bitchord-shell-user.service

What we did NOT do:
  • pacman -R omamobile-shell / omarchy  (would break modem, power, GPU tuning)

**Log out and back in** (or reboot) so Hyprland autostart picks up PATH + stubs.

Verify after login:
  pgrep -af quickshell || echo "ok: no quickshell"
  pgrep -af bitchord-shell

Restore Omarchy shell UI:
  rm -f ~/.local/bin/omarchy-launch-shell ~/.local/bin/omarchy-restart-shell
  rm -f ~/.config/environment.d/99-bitchord-before-omarchy.conf
  rm -f ~/.config/systemd/user/graphical-session.target.wants/bitchord-shell-user.service
  sudo rm -f /usr/local/bin/omarchy-launch-shell /usr/local/bin/omarchy-restart-shell
  loginctl terminate-user $(id -un)   # or reboot

MSG