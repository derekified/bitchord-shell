#!/usr/bin/env bash
# Helpers for systemctl --user from SSH (session bus or logind machine).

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
  unset DBUS_SESSION_BUS_ADDRESS 2>/dev/null || true
  return 1
}

# Run systemctl --user: local session bus, else logind machine (works over SSH).
bitchord_user_systemctl() {
  local u quiet=1
  u="$(bitchord_session_user)"
  [[ -n "$u" ]] || return 1
  [[ "${BITCHORD_VERBOSE:-}" == "1" ]] && quiet=0

  run_sc() {
    if (( quiet )); then
      systemctl "$@" >/dev/null 2>&1
    else
      systemctl "$@"
    fi
  }

  if bitchord_export_user_bus; then
    run_sc --user "$@" && return 0
  fi

  run_sc --user -M "${u}@.host" "$@" && return 0
  return 1
}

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

bitchord_print_user_systemctl_hint() {
  local u
  u="$(bitchord_session_user)"
  cat <<EOF
To control the user service from SSH while the phone UI is unlocked:

  export XDG_RUNTIME_DIR=/run/user/$(bitchord_session_uid)
  export DBUS_SESSION_BUS_ADDRESS=unix:path=\$XDG_RUNTIME_DIR/bus
  systemctl --user start bitchord-shell-user.service

Or:

  systemctl --user -M ${u}@.host start bitchord-shell-user.service
EOF
}