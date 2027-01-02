# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2027-01-02

The first release.

### Added

- The npm package `@avarok/uasift`, with the interface of ua-parser-js 2.0.11: `UAParser`, the enums, the built-in extensions,
  extensions of your own, client hints, the helpers, bot, browser and device detection, and the command-line program.
- The crate `uasift`: the same results in Rust, `no_std`, for the built-in rules and extensions and the detection of bots.
- No dependencies in either, and no `unsafe`.

### Differences from ua-parser-js 2.0.11

- 41 of 26,567 real user agents that the specification was not written from give another result
  ([list](compat/corpus/differences.json)).
- No ready-made file for a `<script>` tag.
- See [docs/COMPAT.md](docs/COMPAT.md) for every row.

[Unreleased]: https://github.com/Avarok-Cybersecurity/uasift/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Avarok-Cybersecurity/uasift/releases/tag/v0.1.0
