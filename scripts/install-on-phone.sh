#!/usr/bin/env bash
# Install BitChord shell on an OrchardLinux / Arch Linux ARM device over SSH.
# Does NOT compile Rust — provide a prebuilt binary (see INSTALL-PHONE.md).
set -euo pipefail

if [[ "${EUID:-0}" -ne 0 ]]; then
  echo "Run as root on the phone: sudo $0" >&2
  exit 1
fi

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
if [[ -f "$SCRIPT_DIR/../system/bitchord-shell.service" ]]; then
  REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
elif [[ -f "$SCRIPT_DIR/../bitchord-shell" && -d "$SCRIPT_DIR/system" ]]; then
  REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
elif [[ -f "$SCRIPT_DIR/bitchord-shell" ]]; then
  REPO_ROOT="$SCRIPT_DIR"
else
  REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
fi
BIN_SRC="${BITCHORD_SHELL_BIN:-}"
INSTALL_ICONS="${BITCHORD_STATUS_ICONS_SRC:-}"
SKIP_WAYDROID="${BITCHORD_SKIP_WAYDROID:-0}"

echo "==> Installing packages (no Rust toolchain)"
pacman -S --needed --noconfirm \
  sdl2 mesa libglvnd wayland \
  networkmanager bluez bluez-utils \
  samba waydroid 2>/dev/null || \
pacman -S --needed --noconfirm \
  sdl2 mesa libglvnd wayland \
  networkmanager bluez bluez-utils samba

if [[ "$SKIP_WAYDROID" != "1" ]]; then
  pacman -S --needed --noconfirm waydroid 2>/dev/null || \
    echo "warning: waydroid not in repos — install manually for BitChord APK" >&2
fi

echo "==> Installing bitchord-shell binary"
if [[ -z "$BIN_SRC" ]]; then
  if [[ -x "$REPO_ROOT/target/aarch64-unknown-linux-gnu/release/bitchord-shell" ]]; then
    BIN_SRC="$REPO_ROOT/target/aarch64-unknown-linux-gnu/release/bitchord-shell"
  elif [[ -x "$REPO_ROOT/target/release/bitchord-shell" ]]; then
    BIN_SRC="$REPO_ROOT/target/release/bitchord-shell"
  elif [[ -x "$REPO_ROOT/bitchord-shell" ]]; then
    BIN_SRC="$REPO_ROOT/bitchord-shell"
  elif [[ -f ./bitchord-shell ]]; then
    BIN_SRC="$(pwd)/bitchord-shell"
  else
    echo "Set BITCHORD_SHELL_BIN=/path/to/bitchord-shell (prebuilt aarch64 binary)." >&2
    exit 1
  fi
fi
install -Dm755 "$BIN_SRC" /usr/bin/bitchord-shell

echo "==> Helper scripts and units"
install -Dm755 "$REPO_ROOT/scripts/bitchord-launch-waydroid.sh" /usr/local/bin/bitchord-launch-waydroid.sh
install -Dm755 "$REPO_ROOT/scripts/extract-deb-icons.sh" /usr/local/bin/bitchord-extract-deb-icons.sh
install -Dm644 "$REPO_ROOT/system/bitchord-shell.service" /etc/systemd/system/bitchord-shell.service
install -Dm644 "$REPO_ROOT/system/bitchord-sync.service" /etc/systemd/system/bitchord-sync.service
install -Dm644 "$REPO_ROOT/system/bitchord-waydroid.service" /etc/systemd/system/bitchord-waydroid.service
install -Dm644 "$REPO_ROOT/system/samba-inbox.conf.snippet" /etc/samba/bitchord-inbox.conf

echo "==> Music sync directories"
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

if [[ "$SKIP_WAYDROID" != "1" ]]; then
  systemctl enable --now bitchord-waydroid.service 2>/dev/null || true
fi
systemctl enable --now bitchord-shell.service bitchord-sync.service smb 2>/dev/null || \
  systemctl enable --now bitchord-shell.service bitchord-sync.service 2>/dev/null || true

cat <<'MSG'

Installed.

  systemctl status bitchord-shell
  journalctl -u bitchord-shell -f

BitChord APK: install into Waydroid, then set local library to:
  /var/lib/bitchord/Music/Library

Mac sync: smb://$(hostname)/bitchord-inbox  (create Samba user: smbpasswd -a bitchord)

MSG