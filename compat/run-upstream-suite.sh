#!/usr/bin/env bash
# Runs ua-parser-js 2.0.11's own test data against uasift (docs/spec/SOURCES.md §4).
#
# The data (AGPL-3.0-or-later) is fetched at run time into a temporary directory outside the
# repository and deleted afterwards; it is never committed and nothing here prints a data file.
# Each case is judged against the black-box oracle in compat/oracle (§4.3): where 2.0.11 meets
# `expect`, uasift must too; elsewhere uasift must return what 2.0.11 returns. Prints counts per
# group only, and exits 1 when a count is not the one in compat/upstream/expected.json.
set -euo pipefail

repo="$(cd "$(dirname "$0")/.." && pwd)"
[ -d "$repo/compat/oracle/node_modules/ua-parser-js" ] || { echo "install the oracle first: npm run oracle:install" >&2; exit 1; }

work="$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/uasift-upstream.XXXXXX")"
trap 'rm -rf "$work"' EXIT

# Only test/data is extracted from the tag's archive; no other upstream file is written to disk.
curl -fsSL https://codeload.github.com/faisalman/ua-parser-js/tar.gz/refs/tags/2.0.11 \
  | tar -xzf - -C "$work" --strip-components=3 ua-parser-js-2.0.11/test/data
[ -d "$work/ua" ] || { echo "the test data did not download" >&2; exit 1; }

node "$repo/compat/upstream/judge.js" "$work"
