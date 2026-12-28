#!/usr/bin/env bash
# Stop systemd units and kill stray shell/player processes (safe to run as root).
set +e

echo "Stopping bitchord-shell / bitchord-player units..."
systemctl stop bitchord-shell.service 2>/dev/null || true
systemctl stop bitchord-player.service 2>/dev/null || true
sleep 1

echo "Killing leftover processes..."
pkill -x bitchord-shell 2>/dev/null || true
pkill -f '/usr/local/bin/bitchord-shell-launch' 2>/dev/null || true
pkill -f '/usr/bin/bitchord-shell' 2>/dev/null || true
pkill -x bitchord 2>/dev/null || true
pkill -f '/usr/local/bin/bitchord-launch-native' 2>/dev/null || true
pkill -f '/usr/bin/bitchord ' 2>/dev/null || true

sleep 1