#!/usr/bin/env bash
# Fully prepare ~/bitchord-install from Origin CI or a local tarball.
#
#   # After you download from Origin → Settings → CI → build-aarch64:
#   ./scripts/fetch-bitchord-shell-install.sh --tarball ~/Downloads/bitchord-shell-aarch64.tar.gz
#
#   # Wait for main's build-aarch64 to pass, then prompt for tarball (no public download API yet):
#   ./scripts/fetch-bitchord-shell-install.sh --wait-ci
#
#   # Same CI recipe as origin.ci.ts on your laptop (needs Docker):
#   ./scripts/fetch-bitchord-shell-install.sh --build
#
set -euo pipefail

ORIGIN_REPO="${ORIGIN_REPO:-doruk-aydin/tmp-515682d61ebf5f49}"
OWNER="${ORIGIN_REPO%%/*}"
NAME="${ORIGIN_REPO#*/}"
BRANCH="${BITCHORD_CI_BRANCH:-main}"
JOB="${BITCHORD_CI_JOB:-build-aarch64}"
ARTIFACT="dist/bitchord-shell-aarch64.tar.gz"
INSTALL_DIR="${BITCHORD_INSTALL_DIR:-$HOME/bitchord-install}"
ORIGIN_WEB="https://origin.cursor.com/${OWNER}/${NAME}"

usage() {
  sed -n '2,12p' "$0" | sed 's/^# \{0,1\}//'
  echo ""
  echo "Environment: ORIGIN_REPO, BITCHORD_INSTALL_DIR, BITCHORD_CI_BRANCH"
}

need_cmd() {
  command -v "$1" >/dev/null 2>&1 || {
    echo "Missing required command: $1" >&2
    exit 1
  }
}

json_field() {
  local json="$1" expr="$2"
  if command -v jq >/dev/null 2>&1; then
    printf '%s' "$json" | jq -r "$expr"
  else
    need_cmd python3
    printf '%s' "$json" | python3 -c "import json,sys; d=json.load(sys.stdin); print($expr)" 2>/dev/null || true
  fi
}

origin_api() {
  local path="$1"
  shift || true
  if ! command -v origin >/dev/null 2>&1; then
    echo "Install Origin CLI and run: origin auth login" >&2
    exit 1
  fi
  origin api "$path" "$@"
}

latest_main_sha() {
  origin_api "/v1/origin/repos/${OWNER}/${NAME}/commits/${BRANCH}" | json_field .sha
}

check_run_for_sha() {
  local sha="$1"
  origin_api "/v1/origin/repos/${OWNER}/${NAME}/commits/${sha}/check-runs?checkName=${JOB}&pageSize=10"
}

run_id_from_details() {
  local details="$1"
  if [[ "$details" =~ /ci/runs/(cirun_[^/]+)/jobs/ ]]; then
    echo "${BASH_REMATCH[1]}"
  fi
}

wait_for_green_main() {
  need_cmd origin
  echo "==> Waiting for ${JOB} on ${BRANCH} (${ORIGIN_REPO})"
  local sha
  while true; do
    sha="$(latest_main_sha)"
    if [[ -z "$sha" || "$sha" == "null" ]]; then
      echo "Could not resolve ${BRANCH} commit (origin api). Check ORIGIN_REPO and auth." >&2
      exit 1
    fi
    local body conclusion status details
    body="$(check_run_for_sha "$sha")"
    conclusion="$(json_field "$body" '.checkRuns[0].conclusion // empty')"
    status="$(json_field "$body" '.checkRuns[0].status // empty')"
    details="$(json_field "$body" '.checkRuns[0].detailsUrl // empty')"
    if [[ "$conclusion" == "success" ]]; then
      echo "==> Green ${JOB} at ${sha:0:12}"
      local run_id
      run_id="$(run_id_from_details "$details")"
      if [[ -n "$run_id" ]]; then
        echo "    CI job: ${ORIGIN_WEB}/ci/runs/${run_id}/jobs/${JOB}"
        echo "    Download: ${ARTIFACT} from that job page (outputs section)."
      fi
      echo "$sha"
      return 0
    fi
    if [[ "$status" == "completed" && "$conclusion" == "failure" ]]; then
      echo "==> Latest ${JOB} on ${BRANCH} failed at ${sha:0:12}" >&2
      if [[ -n "$details" ]]; then
        echo "    ${ORIGIN_WEB}${details#*/codebase/${OWNER}/${NAME}}"
      fi
      echo "    Fix CI or run: $0 --build" >&2
      exit 1
    fi
    echo "    ${sha:0:12} ${status:-pending} ${conclusion:-…} (polling in 30s)"
    sleep 30
  done
}

extract_tarball() {
  local tgz="$1"
  [[ -f "$tgz" ]] || { echo "Not a file: $tgz" >&2; exit 1; }
  mkdir -p "$INSTALL_DIR"
  tar -xzf "$tgz" -C "$INSTALL_DIR"
  echo "==> Installed tree:"
  ls -la "$INSTALL_DIR"
}

build_like_ci() {
  local root
  root="$(cd "$(dirname "$0")/.." && pwd)"
  need_cmd docker
  echo "==> Building ${ARTIFACT} locally (same steps as Origin CI build-aarch64)"
  docker run --rm --privileged -v "$root:/workspace" -w /workspace docker:27.4.0-dind sh -ec '
    docker info
    apk add --no-cache curl bash gcc musl-dev perl make
    curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
    export PATH="$HOME/.cargo/bin:$PATH"
    rustup target add aarch64-unknown-linux-gnu
    cargo install cross --locked
    cross build --release --target aarch64-unknown-linux-gnu --locked
    mkdir -p dist
    strip target/aarch64-unknown-linux-gnu/release/bitchord-shell || true
    install -Dm755 target/aarch64-unknown-linux-gnu/release/bitchord-shell dist/bitchord-shell
    cp -a scripts system dist/
    tar -czf dist/bitchord-shell-aarch64.tar.gz -C dist bitchord-shell scripts system
    ls -la dist/bitchord-shell-aarch64.tar.gz
  '
  extract_tarball "$root/dist/bitchord-shell-aarch64.tar.gz"
}

main() {
  local mode="${1:-}"
  case "$mode" in
    -h|--help|help)
      usage
      exit 0
      ;;
    --tarball)
      shift
      [[ $# -ge 1 ]] || { echo "Usage: $0 --tarball PATH" >&2; exit 1; }
      extract_tarball "$1"
      ;;
    --wait-ci)
      wait_for_green_main >/dev/null
      echo ""
      echo "Origin does not expose job-output downloads on the public REST API yet."
      echo "Download ${ARTIFACT} from the job page above, then run:"
      echo "  $0 --tarball ~/Downloads/bitchord-shell-aarch64.tar.gz"
      ;;
    --build)
      build_like_ci
      ;;
    "")
      echo "Choose --tarball PATH, --wait-ci, or --build (see --help)." >&2
      exit 1
      ;;
    *)
      echo "Unknown option: $mode" >&2
      usage >&2
      exit 1
      ;;
  esac
}

main "$@"