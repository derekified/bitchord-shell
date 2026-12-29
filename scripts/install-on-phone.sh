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
SESSION_USER="${BITCHORD_SESSION_USER:-}"
if [[ -z "$SESSION_USER" ]]; then
  SESSION_USER="$(getent passwd | awk -F: '$3 >= 1000 && $3 < 65534 { print $1; exit }')"
fi
SESSION_UID=""
if [[ -n "$SESSION_USER" ]]; then
  SESSION_UID="$(id -u "$SESSION_USER" 2>/dev/null || true)"
fi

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
resolve_shell_bin() {
  local candidates=()
  if [[ -n "${BITCHORD_SHELL_BIN:-}" ]]; then
    candidates+=("$BITCHORD_SHELL_BIN")
  fi
  candidates+=(
    "$REPO_ROOT/bitchord-shell"
    "$REPO_ROOT/dist/bitchord-shell"
    "$REPO_ROOT/target/release/bitchord-shell"
  )
  local c
  for c in "${candidates[@]}"; do
    if [[ -n "$c" && -f "$c" && -x "$c" ]]; then
      printf '%s' "$c"
      return 0
    fi
  done
  return 1
}

BIN_SRC="$(resolve_shell_bin || true)"
if [[ -z "$BIN_SRC" ]]; then
  ENSURE="$REPO_ROOT/scripts/ensure-bitchord-shell-binary.sh"
  if [[ -x "$ENSURE" ]]; then
    echo "    (no bitchord-shell binary — run ensure script as login user)"
    RUN_USER="${SUDO_USER:-${SESSION_USER:-}}"
    if [[ -n "$RUN_USER" && "$RUN_USER" != root ]]; then
      runuser -u "$RUN_USER" -- env BITCHORD_REPO_ROOT="$REPO_ROOT" "$ENSURE" || true
    else
      env BITCHORD_REPO_ROOT="$REPO_ROOT" "$ENSURE" || true
    fi
    BIN_SRC="$(resolve_shell_bin || true)"
  fi
fi
if [[ -z "$BIN_SRC" ]]; then
  echo "Missing bitchord-shell binary (git clone does not include it)." >&2
  echo "As user ${SUDO_USER:-tablet}: cd $REPO_ROOT && ./scripts/ensure-bitchord-shell-binary.sh" >&2
  echo "Then: sudo BITCHORD_SHELL_BIN=\"$REPO_ROOT/bitchord-shell\" ./scripts/install-on-phone.sh" >&2
  exit 1
fi
echo "    using $BIN_SRC"
file "$BIN_SRC" || true
if [[ -x /usr/local/bin/bitchord-stop-all.sh ]]; then
  /usr/local/bin/bitchord-stop-all.sh || true
elif [[ -x "$REPO_ROOT/scripts/bitchord-stop-all.sh" ]]; then
  bash "$REPO_ROOT/scripts/bitchord-stop-all.sh" || true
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
install -Dm755 "$REPO_ROOT/scripts/bitchord-wayland-env.sh" /usr/local/bin/bitchord-wayland-env.sh
install -Dm755 "$REPO_ROOT/scripts/bitchord-shell-launch.sh" /usr/local/bin/bitchord-shell-launch.sh
install -Dm755 "$REPO_ROOT/scripts/bitchord-launch-native.sh" /usr/local/bin/bitchord-launch-native.sh
install -Dm755 "$REPO_ROOT/scripts/bitchord-doctor.sh" /usr/local/bin/bitchord-doctor
install -Dm755 "$REPO_ROOT/scripts/ensure-bitchord-shell-binary.sh" /usr/local/bin/ensure-bitchord-shell-binary
install -Dm755 "$REPO_ROOT/scripts/bitchord-stop-all.sh" /usr/local/bin/bitchord-stop-all.sh
install -Dm755 "$REPO_ROOT/scripts/bitchord-force-start.sh" /usr/local/bin/bitchord-force-start.sh
install -Dm755 "$REPO_ROOT/scripts/setup-phone.sh" /usr/local/bin/bitchord-setup-phone
install -Dm755 "$REPO_ROOT/scripts/stop-omarchy-shell.sh" /usr/local/bin/stop-omarchy-shell.sh
install -Dm755 "$REPO_ROOT/scripts/switch-from-omarchy.sh" /usr/local/bin/bitchord-switch-from-omarchy
install -Dm755 "$REPO_ROOT/scripts/bitchord-user-session.sh" /usr/local/bin/bitchord-user-session.sh
install -Dm755 "$REPO_ROOT/scripts/bitchord-user-start.sh" /usr/local/bin/bitchord-user-start.sh
install -Dm755 "$REPO_ROOT/scripts/bitchord-suppress-omarchy-osk.sh" /usr/local/bin/bitchord-suppress-omarchy-osk.sh
install -Dm755 "$REPO_ROOT/scripts/bitchord-pick-sdl-driver.sh" /usr/local/bin/bitchord-pick-sdl-driver.sh
install -Dm755 "$REPO_ROOT/scripts/package-aarch64-dist.sh" /usr/local/bin/bitchord-package-aarch64-dist.sh
install -Dm755 "$REPO_ROOT/scripts/enable-bitchord-default-shell.sh" /usr/local/bin/enable-bitchord-default-shell.sh
install -Dm755 "$REPO_ROOT/scripts/omarchy-launch-shell-stub" /usr/local/bin/omarchy-launch-shell-stub
install -Dm755 "$REPO_ROOT/scripts/omarchy-restart-shell-stub" /usr/local/bin/omarchy-restart-shell-stub
install -Dm755 "$REPO_ROOT/scripts/remove-omarchy-mobile-shell.sh" /usr/local/bin/bitchord-remove-omarchy-shell
install -Dm755 "$REPO_ROOT/scripts/extract-deb-icons.sh" /usr/local/bin/bitchord-extract-deb-icons.sh
install -Dm755 "$REPO_ROOT/scripts/extract-deb-assets.sh" /usr/local/bin/bitchord-extract-deb-assets.sh
install -Dm644 "$REPO_ROOT/system/bitchord-shell.service" /etc/systemd/system/bitchord-shell.service
install -Dm644 "$REPO_ROOT/system/bitchord-sync.service" /etc/systemd/system/bitchord-sync.service
install -Dm644 "$REPO_ROOT/system/bitchord-player.service" /etc/systemd/system/bitchord-player.service
install -Dm644 "$REPO_ROOT/system/samba-inbox.conf.snippet" /etc/samba/bitchord-inbox.conf
install -Dm644 "$REPO_ROOT/docs/BITCHORD-NATIVE.md" /usr/share/doc/bitchord-shell/BITCHORD-NATIVE.md
mkdir -p /etc/bitchord
if [[ -n "$SESSION_USER" && -n "$SESSION_UID" ]] && \
   { [[ ! -f /etc/bitchord/player.env ]] || [[ "${BITCHORD_REWRITE_PLAYER_ENV:-}" == "1" ]]; }; then
  cat >/etc/bitchord/player.env <<ENV
# Phone login that owns the Wayland session (required for UI).
BITCHORD_SESSION_USER=$SESSION_USER
XDG_RUNTIME_DIR=/run/user/$SESSION_UID
WAYLAND_DISPLAY=wayland-0
BITCHORD_LIBRARY_PATH=/var/lib/bitchord/Music/Library
# BITCHORD_PLAYER_ARGS='--fullscreen --kiosk'
ENV
elif [[ ! -f /etc/bitchord/player.env ]]; then
  cat >/etc/bitchord/player.env <<'ENV'
# Set to your OrchardLinux login name (who is logged into the graphical session).
BITCHORD_SESSION_USER=
WAYLAND_DISPLAY=wayland-0
XDG_RUNTIME_DIR=/run/user/1000
BITCHORD_LIBRARY_PATH=/var/lib/bitchord/Music/Library
ENV
fi

echo "==> Data dirs"
id -u bitchord &>/dev/null || useradd -r -m -d /var/lib/bitchord bitchord
mkdir -p /var/lib/bitchord/Music/{Inbox,Library}
install -dm755 /usr/share/bitchord-shell/status-icons
install -dm755 /usr/share/bitchord-shell/icons /usr/share/bitchord-shell/fonts
THEME_DEB="${BITCHORD_THEME_DEB:-}"
if [[ -n "$THEME_DEB" && -f "$THEME_DEB" ]]; then
  echo "==> Extract iOS theme .deb (icons + SF Pro)"
  /usr/local/bin/bitchord-extract-deb-assets.sh "$THEME_DEB" /usr/share/bitchord-shell/icons || true
  if [[ -d /usr/share/bitchord-shell/icons/fonts ]]; then
    cp -a /usr/share/bitchord-shell/icons/fonts/. /usr/share/bitchord-shell/fonts/
  fi
fi
if [[ -d "$REPO_ROOT/shaders" ]]; then
  rm -rf /usr/share/bitchord-shell/shaders
  cp -a "$REPO_ROOT/shaders" /usr/share/bitchord-shell/shaders
fi
if [[ -d "$REPO_ROOT/assets" ]]; then
  rm -rf /usr/share/bitchord-shell/assets
  cp -a "$REPO_ROOT/assets" /usr/share/bitchord-shell/assets
fi
chown -R bitchord:bitchord /var/lib/bitchord
if [[ -n "$SESSION_USER" ]]; then
  usermod -aG bitchord "$SESSION_USER" 2>/dev/null || true
  chmod -R g+rwX /var/lib/bitchord/Music
fi
if [[ -n "$INSTALL_ICONS" && -d "$INSTALL_ICONS" ]]; then
  cp -a "$INSTALL_ICONS/." /usr/share/bitchord-shell/status-icons/
fi

grep -q 'bitchord-inbox.conf' /etc/samba/smb.conf 2>/dev/null || \
  echo 'include = /etc/samba/bitchord-inbox.conf' >> /etc/samba/smb.conf

systemctl enable --now NetworkManager bluetooth 2>/dev/null || true
systemctl enable smb 2>/dev/null || true

echo "==> Quit old shell/player and force-start BitChord"
export BITCHORD_SKIP_PLAYER="$SKIP_PLAYER"
if ! /usr/local/bin/bitchord-force-start.sh; then
  echo "Note: force-start failed (often: no Wayland yet). Unlock the display, then: sudo bitchord-force-start.sh" >&2
fi

cat <<MSG

Installed (native Linux — no Android).

Install tree was: $REPO_ROOT
(On the phone this is usually ~/bitchord-shell — same name as the repo.)

Stopped any previous bitchord-shell / bitchord player and force-started systemd units.
UI still needs an active Wayland session (unlock the phone display).

Session user: ${SESSION_USER:-set BITCHORD_SESSION_USER in /etc/bitchord/player.env}

  bitchord-doctor
  journalctl -u bitchord-shell -u bitchord-player -f
  sudo bitchord-force-start.sh

BitChord local library: /var/lib/bitchord/Music/Library
See /usr/share/doc/bitchord-shell/BITCHORD-NATIVE.md

MSG