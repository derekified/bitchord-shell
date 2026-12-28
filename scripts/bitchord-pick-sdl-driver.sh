#!/usr/bin/env bash
# Pick SDL_VIDEODRIVER for kiosk (Wayland first, then KMSDRM).
pick_sdl_driver() {
  if [[ -n "${SDL_VIDEODRIVER:-}" ]]; then
    echo "$SDL_VIDEODRIVER"
    return
  fi
  if [[ -n "${WAYLAND_DISPLAY:-}" && -n "${XDG_RUNTIME_DIR:-}" && -S "${XDG_RUNTIME_DIR}/${WAYLAND_DISPLAY}" ]]; then
    echo wayland
    return
  fi
  if [[ -n "${DISPLAY:-}" ]]; then
    echo x11
    return
  fi
  if [[ -c /dev/dri/card0 ]]; then
    echo kmsdrm
    return
  fi
  echo wayland
}
export SDL_VIDEODRIVER="$(pick_sdl_driver)"