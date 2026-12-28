#!/usr/bin/env bash
# Source after /etc/bitchord/player.env — fills WAYLAND_DISPLAY / XDG_RUNTIME_DIR if missing.
set -euo pipefail

bitchord_detect_wayland() {
  local d w base
  for d in /run/user/*/; do
    [[ -d "$d" ]] || continue
    base="${d%/}"
    for w in "$d"wayland-*; do
      [[ -S "$w" ]] || continue
      export XDG_RUNTIME_DIR="$base"
      export WAYLAND_DISPLAY="${w##*/}"
      return 0
    done
  done
  return 1
}

if [[ -z "${XDG_RUNTIME_DIR:-}" || -z "${WAYLAND_DISPLAY:-}" ]]; then
  bitchord_detect_wayland || true
fi

if [[ -n "${XDG_RUNTIME_DIR:-}" && -n "${WAYLAND_DISPLAY:-}" ]]; then
  sock="$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY"
  if [[ ! -S "$sock" ]]; then
    bitchord_detect_wayland || true
  fi
fi