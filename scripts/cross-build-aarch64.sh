#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PKG_CONFIG_ALLOW_CROSS=1
export PKG_CONFIG_SYSROOT_DIR="${PKG_CONFIG_SYSROOT_DIR:-/usr/aarch64-linux-gnu}"
target="aarch64-unknown-linux-gnu"
rustup target add "$target"
cargo build --release --target "$target"
echo "Binary: target/$target/release/bitchord-shell"