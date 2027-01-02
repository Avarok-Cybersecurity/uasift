## What this changes

<!-- One or two sentences. Link the issue if there is one. -->

## Checklist

- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` passes
- [ ] `cargo test --workspace --release` and `npm test` pass; generated files are up to date (`npm run generate`)
- [ ] `cargo doc --no-deps` is warning-free, and new public items have doc comments
- [ ] Every tracked file that is not generated is still 250 lines or fewer
- [ ] No `unsafe` and no I/O (`#![forbid(unsafe_code)]` stays)
- [ ] Differential tests against ua-parser-js 2.0 and its own suite still pass, and new behaviour has a negative control
- [ ] `CHANGELOG.md` updated under `[Unreleased]` if this changes observable behaviour
- [ ] Title follows conventional commit style, e.g. `feat(rules): a new browser`

## Notes for the reviewer

<!-- Anything non-obvious: a spec citation, a tradeoff, a fixture that had to be regenerated. -->
