#!/usr/bin/env bash
# Stop Omarchy / Omamobile shell UI only. Keeps Hyprland (Wayland) running.
# Omarchy supervises quickshell in omarchy-launch-shell — kill that, not only quickshell.
set +e

echo "Stopping Omarchy shell (quickshell + launcher supervisor)..."

# Supervisor loop relaunches quickshell if you only kill quickshell.
pkill -TERM -f 'omarchy-launch-shell' 2>/dev/null
sleep 0.5
pkill -TERM quickshell 2>/dev/null
sleep 0.5

# Stragglers (mobile package names vary by version)
pkill -TERM -f 'omamobile-shell' 2>/dev/null
pkill -TERM -f 'qs -n -p' 2>/dev/null
pkill -TERM -f 'omamobile.*osk' 2>/dev/null
pkill -TERM -f 'omarchy.*osk' 2>/dev/null

if pgrep -x quickshell >/dev/null || pgrep -f omarchy-launch-shell >/dev/null; then
  echo "Still running — sending SIGKILL"
  pkill -KILL -f 'omarchy-launch-shell' 2>/dev/null
  pkill -KILL quickshell 2>/dev/null
fi

if pgrep -x Hyprland >/dev/null; then
  echo "Hyprland still running (good — BitChord needs this Wayland session)."
elif [[ -z "${SSH_CONNECTION:-}" ]]; then
  echo "WARNING: Hyprland not found. Log in on the display before starting bitchord-shell." >&2
else
  echo "SSH only — Hyprland not visible from here (ok). Unlock the phone display to see BitChord."
fi

pgrep -af 'quickshell|omarchy-launch-shell' || echo "Omarchy shell stopped."