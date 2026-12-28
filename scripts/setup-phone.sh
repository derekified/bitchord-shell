#!/usr/bin/env bash
# One-shot BitChord shell setup on the phone (no manual artifact download).
#   cd ~/bitchord-shell && ./scripts/setup-phone.sh
# Optional: --pull   git pull before setup
#           --with-player   fail if native bitchord binary is missing (default: shell-only)
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
# shellcheck source=bitchord-user-session.sh
source "$SCRIPT_DIR/bitchord-user-session.sh"
cd "$REPO_ROOT"

DO_PULL=0
REQUIRE_PLAYER=0
REPLACE_OMARCHY=0
for arg in "$@"; do
  case "$arg" in
    --pull) DO_PULL=1 ;;
    --with-player) REQUIRE_PLAYER=1 ;;
    --replace-omarchy) REPLACE_OMARCHY=1 ;;
    --remove-omarchy-shell) REPLACE_OMARCHY=1 ;;
    -h|--help)
      sed -n '2,6p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *)
      echo "Unknown option: $arg (try --help)" >&2
      exit 1
      ;;
  esac
done

if [[ "$(id -u)" -eq 0 ]]; then
  echo "Run as your normal user (tablet), not root. The script will ask for sudo when needed." >&2
  exit 1
fi

SESSION_USER="$(id -un)"
SESSION_UID="$(id -u)"

echo "╔══════════════════════════════════════╗"
echo "║  BitChord shell — one-shot setup     ║"
echo "╚══════════════════════════════════════╝"
echo "Repo: $REPO_ROOT"
echo "User: $SESSION_USER ($SESSION_UID)"
echo

if [[ "$DO_PULL" -eq 1 ]] && [[ -d "$REPO_ROOT/.git" ]]; then
  echo "==> git pull"
  git pull --ff-only
fi

chmod +x "$SCRIPT_DIR/ensure-bitchord-shell-binary.sh" 2>/dev/null || true

echo "==> Get bitchord-shell binary (download release or build on device)"
export BITCHORD_REPO_ROOT="$REPO_ROOT"
if ! "$SCRIPT_DIR/ensure-bitchord-shell-binary.sh"; then
  echo "==> Release download failed — installing Rust build deps and compiling on device"
  sudo pacman -Sy --noconfirm
  sudo pacman -S --needed --noconfirm rust cargo sdl2 mesa libglvnd wayland pkg-config base-devel
  export BITCHORD_BUILD_ON_DEVICE=1
  "$SCRIPT_DIR/ensure-bitchord-shell-binary.sh"
fi

SHELL_BIN="$REPO_ROOT/bitchord-shell"
[[ -x "$SHELL_BIN" ]] || { echo "Missing $SHELL_BIN" >&2; exit 1; }

NATIVE_BIN=""
SKIP_PLAYER=1
for candidate in \
  "$REPO_ROOT/bitchord-native" \
  "$REPO_ROOT/bitchord" \
  "$HOME/bitchord-native"; do
  if [[ -x "$candidate" ]]; then
    NATIVE_BIN="$candidate"
    SKIP_PLAYER=0
    break
  fi
done

if [[ "$REQUIRE_PLAYER" -eq 1 && "$SKIP_PLAYER" -eq 1 ]]; then
  echo "No native bitchord player in ~/bitchord-shell (bitchord-native or bitchord)." >&2
  echo "See docs/BITCHORD-NATIVE.md or re-run without --with-player for shell-only." >&2
  exit 1
fi

if [[ "$SKIP_PLAYER" -eq 1 ]]; then
  echo "==> No native player binary found — installing shell chrome only (BITCHORD_SKIP_PLAYER=1)"
else
  echo "==> Found native player: $NATIVE_BIN"
fi

echo "==> System install (sudo)"
sudo \
  BITCHORD_SESSION_USER="$SESSION_USER" \
  BITCHORD_REWRITE_PLAYER_ENV=1 \
  BITCHORD_SHELL_BIN="$SHELL_BIN" \
  BITCHORD_NATIVE_BIN="${NATIVE_BIN:-}" \
  BITCHORD_SKIP_PLAYER="$SKIP_PLAYER" \
  "$SCRIPT_DIR/install-on-phone.sh"

echo
if [[ "$REPLACE_OMARCHY" -eq 1 ]]; then
  echo "==> Remove Omarchy mobile shell UI (keep BitChord)"
  "$SCRIPT_DIR/remove-omarchy-mobile-shell.sh" || "$SCRIPT_DIR/enable-bitchord-default-shell.sh"
  if bitchord_graphical_session_active 2>/dev/null || \
     { source "$SCRIPT_DIR/bitchord-user-session.sh" && bitchord_graphical_session_active; }; then
    "$SCRIPT_DIR/switch-from-omarchy.sh" || true
  else
    echo "Skipping live switch (no Wayland on this SSH session). After unlock on the phone:"
    echo "  sudo bitchord-force-start.sh"
    echo "  # or log out and back in"
  fi
fi

echo "Done. Unlock the display (Wayland), then if needed:"
echo "  sudo bitchord-force-start.sh"
echo "  bitchord-doctor"
echo "  ./scripts/switch-from-omarchy.sh   # stop Quickshell + persistent login hook"