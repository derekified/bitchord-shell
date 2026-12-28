#!/usr/bin/env bash
# Helpers for systemctl --user from SSH (set bus + runtime dir for the GUI login).

bitchord_session_user() {
  local u="${BITCHORD_SESSION_USER:-${SUDO_USER:-$(id -un)}}"
  if [[ "$u" == root || -z "$u" ]]; then
    u="$(getent passwd | awk -F: '$3 >= 1000 && $3 < 65534 { print $1; exit }')"
  fi
  printf '%s' "$u"
}

bitchord_session_uid() {
  local u
  u="$(bitchord_session_user)"
  id -u "$u" 2>/dev/null || true
}

# Export XDG_RUNTIME_DIR / DBUS for systemctl --user. Returns 0 if user bus exists.
bitchord_export_user_bus() {
  local u uid
  u="$(bitchord_session_user)"
  uid="$(id -u "$u" 2>/dev/null || echo "")"
  [[ -n "$uid" ]] || return 1
  export XDG_RUNTIME_DIR="/run/user/$uid"
  if [[ -S "$XDG_RUNTIME_DIR/bus" ]]; then
    export DBUS_SESSION_BUS_ADDRESS="unix:path=$XDG_RUNTIME_DIR/bus"
    return 0
  fi
  return 1
}

bitchord_user_systemctl() {
  if bitchord_export_user_bus; then
    systemctl --user "$@"
    return $?
  fi
  return 1
}

# Enable a user unit without a live D-Bus session (works over SSH).
bitchord_user_unit_enable_offline() {
  local unit="$1"
  local target="${2:-graphical-session.target}"
  local wants="$HOME/.config/systemd/user/${target}.wants"
  mkdir -p "$wants"
  ln -sfn "../${unit}" "$wants/${unit}"
}

bitchord_graphical_session_active() {
  local uid
  uid="$(bitchord_session_uid)"
  [[ -n "$uid" ]] || return 1
  for d in "/run/user/$uid"/wayland-*; do
    [[ -S "$d" ]] && return 0
  done
  return 1
}