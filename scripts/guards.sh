#!/usr/bin/env bash
# CI guards: every tracked source file is at most 250 lines (generated tables aside), both crate roots forbid unsafe
# code, "unsafe" appears nowhere else in the crate sources, no committed text carries a local
# machine path, and nothing of ua-parser-js 2.0.x's upstream test data is committed.
set -euo pipefail
limit=250
offenders=0
fail() { echo "::error$1::$2"; offenders=$((offenders + 1)); }
while IFS= read -r file; do
  lines=$(wc -l < "$file" | tr -d '[:space:]')
  if [ "$lines" -gt "$limit" ]; then
    fail " file=${file}" "${file} has ${lines} lines (limit ${limit})"
  fi
done < <(git ls-files '*.rs' '*.js' '*.mjs' '*.ts' '*.mts' '*.sh' '*.yml' '*.md' ':!:CHANGELOG.md' ':!:docs/spec/**' \
  ':!:js/rules.js' ':!:crates/uasift/src/tables/[b-r]*.rs')
roots=(crates/uasift/src/lib.rs crates/uasift-rules/src/lib.rs)
for root in "${roots[@]}"; do
  grep -q '^#!\[forbid(unsafe_code)\]$' "$root" || fail " file=${root}" "${root} lacks #![forbid(unsafe_code)]"
done
if git grep -n unsafe -- 'crates/*.rs' | grep -v -E '^crates/uasift(-rules)?/src/lib\.rs:[0-9]+:#!\[forbid\(unsafe_code\)\]$'; then
  fail "" "unsafe (code or lint attribute) appears in crate sources outside the forbid lines"
fi
local_paths='/private/t[m]p|/U[s]ers/|/home/[a-z]'
if git grep -n -I -E "$local_paths"; then
  fail "" "a committed file contains a local machine path"
fi
if git ls-files | grep -E '(^|/)test/data/ua(-ch)?/|ua-parser-js-2\.0\.[0-9]+/'; then
  fail "" "upstream ua-parser-js 2.0.x test data is committed; it is fetched at run time only"
fi
[ "$offenders" -eq 0 ] || { echo "${offenders} guard failure(s)"; exit 1; }
echo "guards: all clear"
