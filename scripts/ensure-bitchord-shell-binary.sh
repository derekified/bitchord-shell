#!/usr/bin/env bash
# Put a runnable ./bitchord-shell in the repo root (run as normal user, not root).
set -euo pipefail

REPO_ROOT="${BITCHORD_REPO_ROOT:-}"
if [[ -z "$REPO_ROOT" ]]; then
  SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
  REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
fi

GH_REPO="${BITCHORD_GH_REPO:-derekified/bitchord-shell}"
RELEASE_TAG="${BITCHORD_RELEASE_TAG:-continuous-aarch64}"
TARBALL_NAME="bitchord-shell-aarch64.tar.gz"
OUT="$REPO_ROOT/bitchord-shell"

have_binary() {
  [[ -f "$OUT" && -x "$OUT" ]]
}

extract_from_tgz() {
  local tgz="$1"
  [[ -f "$tgz" ]] || return 1
  echo "==> Extract bitchord-shell from $tgz"
  tar -xzf "$tgz" -C "$REPO_ROOT" bitchord-shell
  chmod +x "$OUT"
  return 0
}

try_local_tarballs() {
  local p
  for p in \
    "$REPO_ROOT/$TARBALL_NAME" \
    "$REPO_ROOT/dist/$TARBALL_NAME" \
    "$HOME/Downloads/$TARBALL_NAME"; do
    extract_from_tgz "$p" && return 0
  done
  [[ -x "$REPO_ROOT/dist/bitchord-shell" ]] && cp -f "$REPO_ROOT/dist/bitchord-shell" "$OUT" && return 0
  [[ -x "$REPO_ROOT/target/release/bitchord-shell" ]] && cp -f "$REPO_ROOT/target/release/bitchord-shell" "$OUT" && return 0
  return 1
}

download_release_tarball() {
  local url="https://github.com/${GH_REPO}/releases/download/${RELEASE_TAG}/${TARBALL_NAME}"
  local dest="$REPO_ROOT/$TARBALL_NAME"
  echo "==> Download $url"
  if command -v curl >/dev/null; then
    curl -fsSL -o "$dest" "$url"
  elif command -v wget >/dev/null; then
    wget -q -O "$dest" "$url"
  else
    return 1
  fi
  extract_from_tgz "$dest"
}

build_on_device() {
  command -v cargo >/dev/null || return 1
  echo "==> Building bitchord-shell on device (cargo build --release)..."
  (cd "$REPO_ROOT" && cargo build --release --locked)
  install -Dm755 "$REPO_ROOT/target/release/bitchord-shell" "$OUT"
}

WANT="$(sed -n 's/^version = "\(.*\)"/\1/p' "$REPO_ROOT/Cargo.toml" 2>/dev/null | head -1 || true)"
current() {
  have_binary || return 1
  [[ -z "$WANT" ]] && return 0
  [[ "$("$OUT" --version 2>&1)" == "bitchord-shell $WANT" ]]
}

if current; then
  file "$OUT"
  exit 0
fi
if have_binary; then
  echo "==> Replacing outdated bitchord-shell binary"
  rm -f "$OUT" "$REPO_ROOT/$TARBALL_NAME"
fi

try_local_tarballs || true
current || rm -f "$OUT"
if have_binary; then
  file "$OUT"
  exit 0
fi

download_release_tarball 2>/dev/null || true
current || rm -f "$OUT"
if have_binary; then
  file "$OUT"
  exit 0
fi

if [[ "${BITCHORD_BUILD_ON_DEVICE:-}" == "1" ]]; then
  if ! command -v cargo >/dev/null; then
    echo "Install Rust: sudo pacman -S rust" >&2
    exit 1
  fi
  build_on_device
  file "$OUT"
  exit 0
fi

cat >&2 <<EOF
No prebuilt bitchord-shell in $REPO_ROOT

Git clone does not include the aarch64 binary. Do one of:

  1) Download ${TARBALL_NAME} (GitHub → Releases → continuous-aarch64) into this folder, then:
       ./scripts/ensure-bitchord-shell-binary.sh

  2) From a laptop with the tarball:
       scp ~/Downloads/${TARBALL_NAME} tablet:~/bitchord-shell/
       ./scripts/ensure-bitchord-shell-binary.sh

  3) Build on the phone:
       sudo pacman -S --needed rust sdl2 mesa libglvnd wayland
       BITCHORD_BUILD_ON_DEVICE=1 ./scripts/ensure-bitchord-shell-binary.sh

Then install:
       sudo BITCHORD_SHELL_BIN="\$HOME/bitchord-shell/bitchord-shell" ./scripts/install-on-phone.sh

EOF
exit 1