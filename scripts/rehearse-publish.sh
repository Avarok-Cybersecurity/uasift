#!/usr/bin/env bash
# Publishes both packages without publishing them. A registry refuses to rehearse a version it
# already has; then only the packing is checked.
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(jq -r .version package.json)

status() { curl -sS --retry 3 -o /dev/null -w '%{http_code}' -A "uasift release rehearsal" "$1"; }

rehearse() { # <url of this version> <command when it is new> <command when it is published>
  local code
  code=$(status "$1")
  case "$code" in
    404) $2 ;;
    200) $3 ;;
    *) echo "::error::$1 answered ${code}"; exit 1 ;;
  esac
}

rehearse "https://crates.io/api/v1/crates/uasift/${version}" \
  "cargo publish --dry-run --locked -p uasift" "cargo package --locked -p uasift --allow-dirty"
rehearse "https://registry.npmjs.org/@avarok%2fuasift/${version}" \
  "npm publish --dry-run --access public" "npm pack --dry-run"
