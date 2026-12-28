#!/usr/bin/env bash
# Install BitChord shell on OrchardLinux / Arch Linux ARM (SSH).
# Does NOT compile Rust. Does NOT install Android/Waydroid.
# You must supply a prebuilt bitchord-shell AND a native Linux bitchord binary.
set -euo pipefail

if [[ "${EUID:-0}" -ne 0 ]]; then
  echo "Run as root on the phone: sudo $0" >&2
  exit 1
fi

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
if [[ -f "$SCRIPT_DIR/../system/bitchord-shell.service" ]]; then
  REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
elif [[ -f "$SCRIPT_DIR/bitchord-shell" && -d "$SCRIPT_DIR/system" ]]; then
  REPO_ROOT="$SCRIPT_DIR"
else
  REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
fi

BIN_SRC="${BITCHORD_SHELL_BIN:-}"
NATIVE_BIN="${BITCHORD_NATIVE_BIN:-}"
SKIP_PLAYER="${BITCHORD_SKIP_PLAYER:-0}"
INSTALL_ICONS="${BITCHORD_STATUS_ICONS_SRC:-}"

echo "==> Sync package databases (required on fresh images)"
if ! pacman -Sy --noconfirm; then
  echo "pacman sync failed. On the phone try:" >&2
  echo "  sudo pacman -Syy" >&2
  echo "  # if still 'could not find database', check /var/lib/pacman/sync/ and mirrorlist" >&2
  exit 1
fi

echo "==> Packages (no Rust, no Waydroid)"
pacman -S --needed --noconfirm \
  sdl2 mesa libglvnd wayland \
  networkmanager bluez bluez-utils samba \
  jre-openjdk

echo "==> bitchord-shell (chrome)"
if [[ -z "$BIN_SRC" ]]; then
  if [[ -x "$REPO_ROOT/bitchord-shell" ]]; then
    BIN_SRC="$REPO_ROOT/bitchord-shell"
  elif [[ -x "$REPO_ROOT/target/release/bitchord-shell" ]]; then
    BIN_SRC="$REPO_ROOT/target/release/bitchord-shell"
  else
    echo "Set BITCHORD_SHELL_BIN= path to prebuilt bitchord-shell (aarch64)." >&2
    exit 1
  fi
fi
install -Dm755 "$BIN_SRC" /usr/bin/bitchord-shell

if [[ "$SKIP_PLAYER" != "1" ]]; then
  echo "==> Native BitChord player"
  if [[ -n "$NATIVE_BIN" && -x "$NATIVE_BIN" ]]; then
    install -Dm755 "$NATIVE_BIN" /usr/bin/bitchord
  elif [[ -x "$REPO_ROOT/bitchord" ]]; then
    install -Dm755 "$REPO_ROOT/bitchord" /usr/bin/bitchord
  elif command -v bitchord >/dev/null; then
    echo "Using existing /usr/bin/bitchord"
  else
    echo "No native bitchord binary. Build from TeamBitChord/BitChord (see docs/BITCHORD-NATIVE.md)," >&2
    echo "then re-run with BITCHORD_NATIVE_BIN=/path/to/bitchord or BITCHORD_SKIP_PLAYER=1 for shell-only." >&2
    exit 1
  fi
fi

echo "==> Units and helpers"
install -Dm755 "$REPO_ROOT/scripts/bitchord-launch-native.sh" /usr/local/bin/bitchord-launch-native.sh
install -Dm755 "$REPO_ROOT/scripts/extract-deb-icons.sh" /usr/local/bin/bitchord-extract-deb-icons.sh
install -Dm644 "$REPO_ROOT/system/bitchord-shell.service" /etc/systemd/system/bitchord-shell.service
install -Dm644 "$REPO_ROOT/system/bitchord-sync.service" /etc/systemd/system/bitchord-sync.service
install -Dm644 "$REPO_ROOT/system/bitchord-player.service" /etc/systemd/system/bitchord-player.service
install -Dm644 "$REPO_ROOT/system/samba-inbox.conf.snippet" /etc/samba/bitchord-inbox.conf
install -Dm644 "$REPO_ROOT/docs/BITCHORD-NATIVE.md" /usr/share/doc/bitchord-shell/BITCHORD-NATIVE.md
mkdir -p /etc/bitchord
if [[ ! -f /etc/bitchord/player.env ]]; then
  cat >/etc/bitchord/player.env <<'ENV'
# Adjust for your login/session (Wayland kiosk).
WAYLAND_DISPLAY=wayland-0
# XDG_RUNTIME_DIR=/run/user/1000
BITCHORD_LIBRARY_PATH=/var/lib/bitchord/Music/Library
ENV
fi

echo "==> Data dirs"
id -u bitchord &>/dev/null || useradd -r -m -d /var/lib/bitchord bitchord
mkdir -p /var/lib/bitchord/Music/{Inbox,Library}
install -dm755 /usr/share/bitchord-shell/status-icons
chown -R bitchord:bitchord /var/lib/bitchord
if [[ -n "$INSTALL_ICONS" && -d "$INSTALL_ICONS" ]]; then
  cp -a "$INSTALL_ICONS/." /usr/share/bitchord-shell/status-icons/
fi

grep -q 'bitchord-inbox.conf' /etc/samba/smb.conf 2>/dev/null || \
  echo 'include = /etc/samba/bitchord-inbox.conf' >> /etc/samba/smb.conf

systemctl enable --now NetworkManager bluetooth 2>/dev/null || true
if [[ "$SKIP_PLAYER" != "1" ]]; then
  systemctl enable --now bitchord-player.service 2>/dev/null || true
fi
systemctl enable --now bitchord-shell.service bitchord-sync.service smb 2>/dev/null || \
  systemctl enable --now bitchord-shell.service bitchord-sync.service 2>/dev/null || true

cat <<'MSG'

Installed (native Linux — no Android).

  systemctl status bitchord-player bitchord-shell
  journalctl -u bitchord-player -f

BitChord local library: /var/lib/bitchord/Music/Library
See /usr/share/doc/bitchord-shell/BITCHORD-NATIVE.md

MSG