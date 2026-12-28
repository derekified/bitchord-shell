#!/usr/bin/env bash
# Create public GitHub repo derekified/bitchord-shell and push main from this checkout.
set -euo pipefail

GH_REPO="${GITHUB_REPO:-derekified/bitchord-shell}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

if ! command -v gh >/dev/null 2>&1; then
  echo "Install GitHub CLI: https://cli.github.com/" >&2
  exit 1
fi

gh auth status >/dev/null 2>&1 || {
  echo "Run: gh auth login" >&2
  exit 1
}

cd "$ROOT"

if gh repo view "$GH_REPO" >/dev/null 2>&1; then
  echo "==> GitHub repo exists: https://github.com/${GH_REPO}"
else
  echo "==> Creating public repo https://github.com/${GH_REPO}"
  gh repo create "$GH_REPO" --public \
    --description "BitChord kiosk shell for OrchardLinux (Rust, aarch64): status bar, Wi‑Fi/BT, Mac→phone sync." \
    --source=. --remote=github --push
  echo "==> Pushed. URL: https://github.com/${GH_REPO}"
  exit 0
fi

if ! git remote get-url github >/dev/null 2>&1; then
  git remote add github "https://github.com/${GH_REPO}.git"
fi

git push -u github main
echo "==> https://github.com/${GH_REPO}"