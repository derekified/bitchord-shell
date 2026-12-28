#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$ROOT/vendor"
for repo in \
  "https://github.com/wyzuk/iplnchr.git" \
  "https://github.com/jhao941/IconKit.git" \
  "https://github.com/Rspoon3/SFSymbols.git"; do
  name="$(basename "$repo" .git)"
  if [[ -d "$ROOT/vendor/$name/.git" ]]; then
    echo "skip $name (already cloned)"
  else
    git clone --depth 1 "$repo" "$ROOT/vendor/$name"
  fi
done