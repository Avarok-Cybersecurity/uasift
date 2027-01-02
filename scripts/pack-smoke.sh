#!/usr/bin/env bash
# Packs the package, installs the tarball into an empty project and uses every subpath and the
# CLI through it: the shipped files list must carry everything the package needs, and nothing of
# the development tree.
set -euo pipefail
repo="$(cd "$(dirname "$0")/.." && pwd)"
work="$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/uasift-pack.XXXXXX")"
trap 'rm -rf "$work"' EXIT

tarball="$(cd "$repo" && npm pack --silent --pack-destination "$work")"
tar -tzf "$work/$tarball" | sort > "$work/contents.txt"
for need in package/js/index.js package/js/index.mjs package/js/index.d.ts package/js/index.d.mts \
  package/js/enums.json package/js/cli.js package/js/rules.js package/NOTICE \
  package/LICENSE-MIT package/LICENSE-APACHE; do
  grep -qx "$need" "$work/contents.txt" || { echo "the tarball lacks $need" >&2; exit 1; }
done
if grep -E '^package/(crates|test|compat|bench|docs|target|scripts|fuzz)/' "$work/contents.txt"; then
  echo "the tarball carries development files" >&2
  exit 1
fi

cd "$work"
npm init -y >/dev/null
npm install --silent --no-audit --no-fund "./$tarball"
node -e '
const assert = require("node:assert");
const UAParser = require("@avarok/uasift");
const r = UAParser("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36");
assert.strictEqual(r.browser.toString(), "Chrome 120.0.0.0");
assert.strictEqual(UAParser("curl/8.0", require("@avarok/uasift/extensions").Bots).browser.type, "cli");
assert.strictEqual(require("@avarok/uasift/enums").BrowserName.CHROME, "Chrome");
assert.strictEqual(require("@avarok/uasift/helpers").getDeviceVendor("SM-G991B"), "Samsung");
assert.strictEqual(require("@avarok/uasift/bot-detection").isBot("Googlebot/2.1"), true);
assert.strictEqual(typeof require("@avarok/uasift/browser-detection").isFromEU, "function");
assert.strictEqual(typeof require("@avarok/uasift/device-detection").isAppleSilicon, "function");
'
node --input-type=module -e '
import assert from "node:assert";
import { UAParser } from "@avarok/uasift";
import { Vehicles } from "@avarok/uasift/extensions";
assert.strictEqual(new UAParser("curl/8.0").getUA(), "curl/8.0");
assert.ok(Object.isFrozen(Vehicles));
'
out="$(./node_modules/.bin/ua-parser-js curl/8.0)"
echo "$out" | grep -q '"type": "cli"' || { echo "the ua-parser-js bin did not run" >&2; exit 1; }
./node_modules/.bin/uasift --help | grep -q '^Usage: npx ua-parser-js' || { echo "the uasift bin did not run" >&2; exit 1; }
echo "pack smoke: ok"
echo "$tarball: $(wc -l < contents.txt | tr -d ' ') files"
