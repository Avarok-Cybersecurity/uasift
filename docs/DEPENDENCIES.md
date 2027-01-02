# Dependencies

Counted on 2 January 2027, on all levels.

| | packages besides itself |
|---|---:|
| `@avarok/uasift` (npm) | 0 |
| `uasift` (crates.io) | 0 |
| ua-parser-js 2.0.11 | 3 |
| ua-parser-js 1.0.42 | 0 |

The 3 are detect-europe-js, is-standalone-pwa and ua-is-frozen. They are small, MIT, and by the author of ua-parser-js himself.

Count them: `npm install ua-parser-js@2.0.11` in an empty folder and `npm ls --all`; `cargo tree -p uasift` here.

Every package in an installation is a place where somebody else's mistake or stolen account can reach you. None lowers that
risk. It does not remove it: you still depend on uasift.

What was written here instead: the three functions of those packages, the search for literals, and in the crate a matcher for the
patterns, because the rules need look-ahead, which the usual regex crate leaves out on purpose.

To build and test, and never to use it, this repository needs `typescript` and `@types/node` from npm, and for the generator
`crates/uasift-rules`, which is not published, the crates `regex`, `regex-syntax`, `aho-corasick` and `fancy-regex`. The original is
installed only to compare with and to measure. None of them is in what you install.

Releases are published from [`release.yml`](../.github/workflows/release.yml) by trusted publishing, on npm with provenance: npm
shows from which commit a version was built. An exact pin means that no later version reaches you before you choose it. Tools such
as Renovate still offer you new versions, as a pull request that you can read first.
