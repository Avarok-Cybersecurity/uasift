# Contributing to uasift

Thanks for helping. Bug reports with the user agent and what you expected, benchmark results from other machines,
and fixes are all welcome.

## Ground rules

- **Clean room.** uasift is an independent implementation. Do not copy, paraphrase or consult
  the source code of ua-parser-js 2.x (AGPL) or any other copyleft library when writing code here.
  Its public documentation and black-box behaviour are fine. If you have read its source
  recently, say so in the PR and limit yourself to tests and documentation.
- **Rules have one home.** Change `crates/uasift-rules/src/rules/`, then run `npm run generate`. Files that
  say `@generated` are never edited. Each rule names its source.
- **No `unsafe`.** The crate has `#![forbid(unsafe_code)]`; CI checks it.
- **Files stay at or under 250 lines.** Split along a real seam.
- **Tests first.** A bug fix starts with a failing test. A new check is shown to fail once
  (break the code, watch the test go red, restore) and the PR says how.
- **Compatibility.** Behaviour follows `docs/spec/` and `docs/COMPAT.md`. A deliberate
  difference from ua-parser-js 2.0 needs a row in `docs/COMPAT.md` and a named test.

## Before you open a pull request

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --release
npm ci && npm test && npm run check:types
bash scripts/guards.sh
npm run oracle:install && npm run differential && npm run upstream-suite
```

Benchmarks (`bench/`) are optional for most changes; if you claim a speed-up, include the
JSON lines from a `bench.yml` run on a GitHub-hosted runner for before and after.

## Licence

uasift is licensed under either of MIT or Apache-2.0 at your option. Unless you explicitly
state otherwise, any contribution intentionally submitted for inclusion in uasift by you,
as defined in the Apache-2.0 licence, shall be dual licensed as above, without any additional
terms or conditions.
