#!/usr/bin/env bash
# Pack release tarball (must match origin.ci.ts + GitHub Actions).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
BIN="${1:-target/aarch64-unknown-linux-gnu/release/bitchord-shell}"
[[ -f "$BIN" ]] || { echo "missing binary: $BIN" >&2; exit 1; }
mkdir -p dist
strip "$BIN" 2>/dev/null || true
install -Dm755 "$BIN" dist/bitchord-shell
rm -rf dist/scripts dist/system dist/shaders dist/assets dist/config
cp -a scripts system assets config Cargo.toml dist/
rm -rf dist/assets/fonts dist/assets/theme
tar -czf dist/bitchord-shell-aarch64.tar.gz -C dist bitchord-shell scripts system assets config Cargo.toml
ls -la dist/bitchord-shell-aarch64.tar.gz
tar -tzf dist/bitchord-shell-aarch64.tar.gz | head -20