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

BIN="${BITCHORD_NATIVE_BIN:-/usr/bin/bitchord}"
LIB="${BITCHORD_LIBRARY_PATH:-/var/lib/bitchord/Music/Library}"

if [[ ! -x "$BIN" ]]; then
  echo "bitchord-launch-native: missing executable: $BIN" >&2
  echo "Install the Linux ARM build from BitChord (see docs/BITCHORD-NATIVE.md) or set BITCHORD_NATIVE_BIN." >&2
  exit 127
fi

wait_for_wayland() {
  local i
  for i in $(seq 1 90); do
    source /usr/local/bin/bitchord-wayland-env.sh
    [[ -n "${XDG_RUNTIME_DIR:-}" && -n "${WAYLAND_DISPLAY:-}" && -S "$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY" ]] && return 0
    sleep 2
  done
  echo "bitchord-launch-native: no Wayland socket — start Orchard/graphical session first." >&2
  return 1
}
wait_for_wayland

export BITCHORD_LIBRARY_PATH="$LIB"
export BITCHORD_DATA_DIR="${BITCHORD_DATA_DIR:-/var/lib/bitchord/.local/share/bitchord}"

# Optional: BITCHORD_PLAYER_ARGS='--fullscreen --kiosk' in player.env if your build supports them.
read -r -a EXTRA_ARGS <<< "${BITCHORD_PLAYER_ARGS:-}"

RUN_AS=()
if [[ -n "$SESSION_USER" && "$(id -un)" != "$SESSION_USER" ]]; then
  RUN_AS=(runuser -u "$SESSION_USER" --)
fi

exec "${RUN_AS[@]}" env \
  BITCHORD_LIBRARY_PATH="$BITCHORD_LIBRARY_PATH" \
  BITCHORD_DATA_DIR="$BITCHORD_DATA_DIR" \
  XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-}" \
  WAYLAND_DISPLAY="${WAYLAND_DISPLAY:-}" \
  "$BIN" "${EXTRA_ARGS[@]}" "$@"