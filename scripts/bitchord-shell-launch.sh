#!/usr/bin/env bash
set -euo pipefail

ENV_FILE=/etc/bitchord/player.env
[[ -f "$ENV_FILE" ]] && set -a && # shellcheck source=/etc/bitchord/player.env
  source "$ENV_FILE" && set +a

# shellcheck source=bitchord-wayland-env.sh
source /usr/local/bin/bitchord-wayland-env.sh

SESSION_USER="${BITCHORD_SESSION_USER:-}"
if [[ -z "$SESSION_USER" ]]; then
  SESSION_USER="$(getent passwd | awk -F: '$3 >= 1000 && $3 < 65534 { print $1; exit }')"
fi
if [[ -z "$SESSION_USER" ]]; then
  echo "bitchord-shell-launch: set BITCHORD_SESSION_USER in $ENV_FILE (your phone login name)." >&2
  exit 1
fi

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"

wait_for_wayland() {
  local i
  for i in $(seq 1 90); do
    # shellcheck source=bitchord-wayland-env.sh
    source /usr/local/bin/bitchord-wayland-env.sh
    [[ -n "${XDG_RUNTIME_DIR:-}" && -n "${WAYLAND_DISPLAY:-}" && -S "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY" ]] && return 0
    sleep 2
  done
  echo "bitchord-shell-launch: no Wayland socket (is the compositor / Orchard session running?)." >&2
  echo "  log in on the device, or set WAYLAND_DISPLAY and XDG_RUNTIME_DIR in $ENV_FILE" >&2
  return 1
}

wait_for_wayland

# shellcheck source=bitchord-pick-sdl-driver.sh
source "${SCRIPT_DIR}/bitchord-pick-sdl-driver.sh" 2>/dev/null || \
  source /usr/local/bin/bitchord-pick-sdl-driver.sh 2>/dev/null || \
  export SDL_VIDEODRIVER="${SDL_VIDEODRIVER:-wayland}"
SESSION_HOME="$(getent passwd "$SESSION_USER" | cut -d: -f6)"

SUPPRESS="$SCRIPT_DIR/bitchord-suppress-omarchy-osk.sh"
[[ -f "$SUPPRESS" ]] || SUPPRESS=/usr/local/bin/bitchord-suppress-omarchy-osk.sh
[[ -x "$SUPPRESS" ]] && "$SUPPRESS" || true

RUN_AS=(runuser -u "$SESSION_USER" --)
if [[ "$(id -un)" == "$SESSION_USER" ]]; then
  RUN_AS=()
fi

exec "${RUN_AS[@]}" env \
  GTK_IM_MODULE=none \
  QT_IM_MODULE=none \
  SDL_IM_MODULE=none \
  GLIMMER_IM_MODULE=none \
  MOZ_DISABLE_IMMODULE=1 \
  SDL_IME_SHOW_UI=0 \
  SDL_IME_INTERNAL_EDITING=0 \
  SDL_VIDEODRIVER="$SDL_VIDEODRIVER" \
  HOME="$SESSION_HOME" \
  BITCHORD_ICON_DIR="${BITCHORD_ICON_DIR:-/usr/share/bitchord-shell/theme}" \
  BITCHORD_FONT_DIR="${BITCHORD_FONT_DIR:-/usr/share/bitchord-shell/fonts}" \
  BITCHORD_LIBRARY_PATH="${BITCHORD_LIBRARY_PATH:-/var/lib/bitchord/Music/Library}" \
  BITCHORD_SHELL_FULLSCREEN="${BITCHORD_SHELL_FULLSCREEN:-1}" \
  XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-}" \
  WAYLAND_DISPLAY="${WAYLAND_DISPLAY:-}" \
  /usr/bin/bitchord-shell "$@"