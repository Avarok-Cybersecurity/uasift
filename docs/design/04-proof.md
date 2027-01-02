# 04 — How equal results are checked

The reference is always the original package, installed at version 2.0.11 and only called.

| Check | What | Where |
|---|---|---|
| Recorded results | 58,616 user agents, 93,216 with extensions, client hints, detection functions and enums, every field | `test/golden.test.js`, `crates/uasift/tests/golden.rs` |
| Unseen user agents | 26,567 real strings from two public collections that the specification was not written from; every difference is in [`differences.json`](../../compat/corpus/differences.json) | `compat/corpus/run.mjs` |
| Variations | 20,000 strings cut, spliced, shuffled and re-cased, each without and with every extension, and 5,000 sets of headers; at least 99.9 % have to agree | `compat/differential/run.mjs` |
| The original's own test data | 2,127 cases, fetched for the run; the number that passes is fixed in [`expected.json`](../../compat/upstream/expected.json) | `compat/run-upstream-suite.sh` |
| The crate against a second engine | random strings, with and without extensions, compared with the same rules run by the `regex` crate | `crates/uasift/tests/reference.rs` |
| WebAssembly | the recorded strings again, inside a module without imports | `scripts/wasm/check.mjs` |
| Time | long repetitions of every piece of the rules | `crates/uasift/tests/reference.rs`, `test/hostile.test.js` |
| Anything at all | `cargo fuzz` on the crate | `fuzz/` |
| Types | `tsc --strict` over a file that uses every export | `npm run check:types` |
| Generated files | what is committed is what the generator writes | `gen -- --check` in CI |

All of them run on every change.

## What the numbers say

- On the recorded results there are six strings, none of them a real user agent, that no rule explains
  ([list](../../compat/unexplained.json)). With a single extension instead of all of them, seven more strings differ, one of them a real crawler
  ([list](../../compat/differential/known.json)). Everything else is equal. The specification was written from
  these strings, so this shows that it was implemented, not that it is complete.
- The unseen strings show how complete it is: 26,526 of 26,567 give the same result in all twelve fields.
- Of the original's own 2,127 test cases 2,065 pass. 40 of the other 62 are device models. They are
  rarer on real traffic than in a test suite, which has one case for each.

A check counts only after it has been seen to fail. Each of them was run once against code that had been broken for it.
