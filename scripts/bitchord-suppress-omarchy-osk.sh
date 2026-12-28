#!/usr/bin/env bash
# Omarchy Mobile pops the GNOME on-screen keyboard when apps use Wayland text-input.
# BitChord is touch-only (no text fields) — keep OSK down while the shell runs.
set +e

export GTK_IM_MODULE=none
export QT_IM_MODULE=none
export SDL_IM_MODULE=none
export GLIMMER_IM_MODULE=none
export MOZ_DISABLE_IMMODULE=1

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=bitchord-user-session.sh
[[ -f "$SCRIPT_DIR/bitchord-user-session.sh" ]] && source "$SCRIPT_DIR/bitchord-user-session.sh"

# osk-guard re-enables the a11y keyboard when it thinks it should be on.
for unit in omamobile-osk-guard.service omarchy-osk-guard.service; do
  bitchord_user_systemctl stop "$unit" 2>/dev/null || true
done

if [[ "${BITCHORD_GSETTINGS_OSK_OFF:-1}" == "1" ]] && command -v gsettings >/dev/null; then
  export GSETTINGS_BACKEND="${GSETTINGS_BACKEND:-dconf}"
  gsettings set org.gnome.desktop.a11y.applications screen-keyboard-enabled false 2>/dev/null || true
fi

pkill -TERM -f 'omamobile.*osk' 2>/dev/null || true
pkill -TERM -f 'omarchy.*osk' 2>/dev/null || true