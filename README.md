<div align="center">

<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/mark-ondark.svg"> <img src="assets/mark.svg"
alt="uasift" height="72">
</picture>

# uasift

**A drop-in replacement for ua-parser-js 2.0.11: the same interface, 9.6 times faster, without dependencies.**

Browser, engine, operating system, device, processor, crawlers and client hints from a user-agent string.
For Node.js and bundlers as [`@avarok/uasift`](https://www.npmjs.com/package/@avarok/uasift), for Rust as [`uasift`](https://crates.io/crates/uasift). MIT OR Apache-2.0.

[![npm](https://img.shields.io/npm/v/@avarok/uasift?style=flat-square&color=7c3aed)](https://www.npmjs.com/package/@avarok/uasift)
[![crates.io](https://img.shields.io/crates/v/uasift?style=flat-square&color=7c3aed)](https://crates.io/crates/uasift)
[![CI](https://img.shields.io/github/actions/workflow/status/Avarok-Cybersecurity/uasift/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/Avarok-Cybersecurity/uasift/actions/workflows/ci.yml)
[![docs.rs](https://img.shields.io/docsrs/uasift?style=flat-square)](https://docs.rs/uasift)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square)](#license)
[![dependencies](https://img.shields.io/badge/dependencies-0%20(ua--parser--js%202%3A%203)-475569?style=flat-square)](docs/DEPENDENCIES.md)
[![same results](https://img.shields.io/badge/26%2C567%20unseen%20user%20agents-99.8%25%20the%20same%20result-7c3aed?style=flat-square)](docs/design/04-proof.md)
[![upstream test data](https://img.shields.io/badge/ua--parser--js%202.0.11's%20own%20test%20data-2%2C065%20of%202%2C127%20pass-7c3aed?style=flat-square)](docs/design/04-proof.md)
[![speed](https://img.shields.io/badge/speed-9.6%C3%97%20faster%20than%20ua--parser--js%202.0.11-475569?style=flat-square)](#benchmarks)

[Quick start](#quick-start) · [Migrating from ua-parser-js](#migrating-from-ua-parser-js) · [Benchmarks](#benchmarks) ·
[Limits](#what-this-does-not-prove) · [FAQ](#questions-people-ask) · Website: [uasift.avarok.net](https://uasift.avarok.net)

</div>

---

ua-parser-js has two current lines: 1.x under the MIT licence, and since 2.0.0-beta.1 of 5 October 2023 2.x under AGPL-3.0-or-later.
They give different results for many strings. uasift has the interface and the results of 2.0.11 under MIT OR Apache-2.0, apart from
a few [known differences](docs/COMPAT.md#differences). If 1.x does what you need, stay with it: it is MIT and was last updated in December 2026.

## Quick start

```sh
npm install --save-exact @avarok/uasift@0.1.0
```

```js
import { UAParser } from "@avarok/uasift";

const ua = "Mozilla/5.0 (Linux; Android 16; SM-S938B) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0 Mobile Safari/537.36";
const { browser, os, device } = UAParser(ua);
// browser: { name: "Mobile Chrome", version: "143.0.0.0", major: "143" }
// os:      { name: "Android", version: "16" }
// device:  { type: "mobile", model: "SM-S938B", vendor: "Samsung" }
```

Crawlers and other programs, and the client hints that say what the user agent no longer does:

```js
import { Bots } from "@avarok/uasift/extensions";
import { isBot, isAICrawler } from "@avarok/uasift/bot-detection";

const gpt = "Mozilla/5.0 AppleWebKit/537.36 (KHTML, like Gecko); compatible; GPTBot/1.3; +https://openai.com/gptbot";
UAParser(gpt, Bots).browser; // { name: "GPTBot", version: "1.3", major: "1", type: "crawler" }
isBot(gpt) && isAICrawler(gpt); // true

UAParser(request.headers).withClientHints().os; // { name: "Windows", version: "11" }, not "10"
```

In Rust, with `uasift = "=0.1.0"` in Cargo.toml:

```rust
let parsed = uasift::parse(user_agent);
assert_eq!(parsed.browser.name.as_deref(), Some("Mobile Chrome"));
```

Anyone can send any user agent. Use the result for statistics and layout, never to decide who may do something.

## Migrating from ua-parser-js

The pin is exact, so no later version reaches you before you choose it:

```diff
- "ua-parser-js": "2.0.11"
+ "@avarok/uasift": "0.1.0"
```

```diff
- import { UAParser } from "ua-parser-js";
+ import { UAParser } from "@avarok/uasift";
```

`/enums`, `/extensions`, `/helpers`, `/bot-detection`, `/browser-detection` and `/device-detection` have the same names. From 1.x, read what
changed in 2.0 in the [changelog](https://github.com/faisalman/ua-parser-js/blob/master/CHANGELOG.md) of ua-parser-js first: it holds for uasift too.

| | ua-parser-js 1.0.42 | ua-parser-js 2.0.11 | uasift 0.1.0 |
|---|---|---|---|
| licence | MIT | AGPL-3.0-or-later, or a commercial one from $14 | MIT OR Apache-2.0 |
| [other npm packages](docs/DEPENDENCIES.md), all levels | 0 | 3 | 0 |
| built-in extensions, client hints, bot detection | no | yes | yes, the same |
| unseen real user agents with the result of 2.0.11 | 70 % (browscap) | | 99.8 % |
| file for a `<script>` tag, jQuery plugin | yes | yes | no |
| in a browser bundle, minified and compressed | 9 KB | 12 KB | 31 KB |
| Rust | no | no | yes |
| first release | 2012 | 2023 | 2027 |

Every known difference: [docs/COMPAT.md](docs/COMPAT.md).

## Benchmarks

"Real traffic" is the 10,100 user agents of the npm package [user-agents](https://www.npmjs.com/package/user-agents), which come from visits to websites.
Method: [docs/design/05-bench.md](docs/design/05-bench.md).

<!-- bench:start (generated by scripts/bench-charts.mjs; do not edit) -->
Machine: AMD EPYC 9V45 96-Core Processor, 4 vCPUs, 16 GB RAM, Linux 7.0.0-1020-azure x64, Node 22.23.5 (a shared GitHub-hosted runner). Each cell is the median of 5 fresh Node processes; each process makes 1 untimed pass over the workload's UAs, then 5 timed passes, and reports its median pass; "load and parse once" is timed from before the library is loaded, in a process that has done nothing else. UAs/s counts calls per second; µs/UA p50 and p99 are taken over the 5 processes. Highest 1-minute load when a process started: 1.76. Before anything was timed, each drop-in library's output (all twelve fields) was compared with ua-parser-js 2.0.11's on every UA of the workload; bowser has another API and result shape, so its output is not compared. The crate runs without Node, in the program [`throughput`](crates/uasift/examples/throughput.rs), which reports the median of its passes; its output is checked by the golden tests. The last column is uasift's UAs/s divided by that library's (above 1× means uasift is faster). A library that has no such call, or was not timed on it, has no row. Raw data: [`bench/results/2027-01-02-github-ubuntu-24.04-x64.jsonl`](bench/results/2027-01-02-github-ubuntu-24.04-x64.jsonl).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/bench-dark.svg">
  <img src="assets/bench.svg" alt="User agents parsed per second for each library and workload, as in the table below" width="100%">
</picture>

| workload | UAs | library | UAs/s | µs/UA p50 | µs/UA p99 | output vs ua-parser-js 2.0.11 | uasift × |
|---|---:|---|---:|---:|---:|---|---:|
| getResult(), real traffic | 10,100 | uasift 0.1.0 | 237k/s | 4.21 µs | 4.29 µs | identical | – |
| getResult(), real traffic | 10,100 | uasift crate (Rust) 0.1.0 | 457k/s | 2.19 µs | 2.25 µs | the same rules | 0.52× |
| getResult(), real traffic | 10,100 | ua-parser-js 2.0.11 | 24.8k/s | 40.3 µs | 41.8 µs | reference | 9.55× |
| getResult(), real traffic | 10,100 | ua-parser-js 1.0.42 | 99.0k/s | 10.1 µs | 10.4 µs | differs on 6,492 of 10,100 | 2.40× |
| getResult(), real traffic | 10,100 | bowser 2.15.1 (other API) | 133k/s | 7.54 µs | 7.64 µs | not compared (other API) | 1.79× |
| getResult(), full corpus | 58,587 | uasift 0.1.0 | 223k/s | 4.49 µs | 4.61 µs | differs on 6 of 58,587 | – |
| getResult(), full corpus | 58,587 | uasift crate (Rust) 0.1.0 | 230k/s | 4.35 µs | 4.48 µs | the same rules | 0.97× |
| getResult(), full corpus | 58,587 | ua-parser-js 2.0.11 | 19.6k/s | 51.1 µs | 51.4 µs | reference | 11.38× |
| getResult(), full corpus | 58,587 | ua-parser-js 1.0.42 | 50.9k/s | 19.7 µs | 19.9 µs | differs on 17,539 of 58,587 | 4.38× |
| getResult(), full corpus | 58,587 | bowser 2.15.1 (other API) | 103k/s | 9.68 µs | 9.80 µs | not compared (other API) | 2.16× |
| load the package and parse once | 1 | uasift 0.1.0 | 72.5/s | 13797 µs | 14903 µs | identical | – |
| load the package and parse once | 1 | ua-parser-js 2.0.11 | 68.6/s | 14588 µs | 15215 µs | reference | 1.06× |
| load the package and parse once | 1 | ua-parser-js 1.0.42 | 111/s | 9025 µs | 9188 µs | identical | 0.65× |
| load the package and parse once | 1 | bowser 2.15.1 (other API) | 209/s | 4789 µs | 4977 µs | not compared (other API) | 0.35× |
| getResult(), one Chrome UA | 10,000 | uasift 0.1.0 | 306k/s | 3.27 µs | 3.37 µs | identical | – |
| getResult(), one Chrome UA | 10,000 | uasift crate (Rust) 0.1.0 | 452k/s | 2.21 µs | 2.29 µs | the same rules | 0.68× |
| getResult(), one Chrome UA | 10,000 | ua-parser-js 2.0.11 | 24.3k/s | 41.2 µs | 41.7 µs | reference | 12.60× |
| getResult(), one Chrome UA | 10,000 | ua-parser-js 1.0.42 | 74.8k/s | 13.4 µs | 13.6 µs | identical | 4.09× |
| getResult(), one Chrome UA | 10,000 | bowser 2.15.1 (other API) | 162k/s | 6.18 µs | 6.25 µs | not compared (other API) | 1.89× |
| getBrowser(), real traffic | 10,100 | uasift 0.1.0 | 608k/s | 1.64 µs | 1.71 µs | identical | – |
| getBrowser(), real traffic | 10,100 | ua-parser-js 2.0.11 | 101k/s | 9.89 µs | 11.0 µs | reference | 6.02× |
| getBrowser(), real traffic | 10,100 | ua-parser-js 1.0.42 | 273k/s | 3.66 µs | 3.71 µs | differs on 792 of 10,100 | 2.22× |
| getBrowser(), real traffic | 10,100 | bowser 2.15.1 (other API) | 265k/s | 3.78 µs | 3.91 µs | not compared (other API) | 2.30× |
| 10 extensions, real traffic | 10,100 | uasift 0.1.0 | 110k/s | 9.12 µs | 9.32 µs | identical | – |
| 10 extensions, real traffic | 10,100 | ua-parser-js 2.0.11 | 17.2k/s | 58.1 µs | 60.8 µs | reference | 6.37× |
| isBot(), real traffic | 10,100 | uasift 0.1.0 | 429k/s | 2.33 µs | 2.42 µs | identical | – |
| isBot(), real traffic | 10,100 | ua-parser-js 2.0.11 | 67.3k/s | 14.9 µs | 15.2 µs | reference | 6.37× |
<!-- bench:end -->

## What this does not prove

- **Parsing a user agent is rarely what you wait for.** 40 microseconds once per request is nothing. It adds up over millions of log lines.
- **In a page it is no gain.** Loading it and parsing one string takes as long as with 2.0.11 and longer than with 1.x, and the bundle is larger.
- **"The same" means tested.** 41 of 26,567 real strings that were not used to write it gave another result, and 62 of the 2,127 cases in
  the original's own test data do, mostly rare phones. New browsers and devices reach ua-parser-js first.
- **One kind of machine.** The table comes from one virtual machine. Ratios vary with the processor and with the strings.
- **It is new.** Version 0.1 has no history in production.

## Compatibility

- npm: Node.js 20 or newer and bundlers, as CommonJS or ES module, with types.
- Rust 1.85, `no_std` with `alloc`, WebAssembly. The crate has the rules, the extensions and bot detection, and no client hints.
- What is checked and how: [docs/design/04-proof.md](docs/design/04-proof.md).

## How it works

- **First what can match, then what does.** The original's way is to try some 450 patterns from the top. uasift finds in one
  pass which words of the patterns are in the string. That leaves about nine to try, in the same order.
- **One source, two packages.** The rules are written once, each with where it comes from. The crate and the JavaScript are generated from them.
- **Bounded time.** Only the first 500 characters are read, as in the original. In the crate, the work for a pattern is
  limited by its length times the string's. In JavaScript the patterns run in the engine's own RegExp; the slowest of
  20,000 strings made to be slow takes about a millisecond.

Design notes: [docs/DESIGN.md](docs/DESIGN.md).

## Questions people ask

**What is the licence of ua-parser-js?** MIT up to 2.0.0-alpha.3 and for all of 1.x, including 1.0.42 of December 2026. AGPL-3.0-or-later for 2.x
since 2.0.0-beta.1. Its author also sells 2.x under commercial licences, for 14 to 599 dollars once.

**Should I use uasift or stay on 1.x?** Stay if its results are enough. uasift is for those who want what 2.x recognises, extensions and
client hints, under a permissive licence, or who parse many strings. [This article](docs/should-you-replace-ua-parser-js.md) makes the case against uasift first.

**Is it copied from ua-parser-js?** In part, and openly: most patterns come from its MIT releases 1.0.42 and 2.0.0-alpha.3. What 2.0.11 does beyond
them was described from its documentation and its behaviour. [NOTICE](NOTICE) has the details.

**Why is the npm package not Rust in WebAssembly?** It was, and was slower. The engine's own regular expressions beat a matcher inside WebAssembly
([measurements](docs/design/02-architecture.md#why-not-webassembly)).

**How do I detect AI crawlers?** `isAICrawler(ua)` for those that collect, `isAIAssistant(ua)` for those that fetch for a person. Both believe what the string says.

**Can I add rules of my own?** Yes, in the format of ua-parser-js, as the second argument.

## Contributing and security

See [CONTRIBUTING.md](CONTRIBUTING.md) (clean-room rules apply) and [SECURITY.md](SECURITY.md) for private reports.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.
Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in uasift by you, as
defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions. See
[NOTICE](NOTICE) for the MIT notice of ua-parser-js and for how uasift was written. It is not affiliated with ua-parser-js.

---
<!-- more-software:begin -->Enjoy superior, free, open-source, non-GPL licensed software? Consider following Thomas Braun
([GitHub](https://github.com/tbraun96) ◆ [thomaspbraun.com](https://thomaspbraun.com) ◆ [LinkedIn](https://linkedin.com/in/tpbraun) ◆ [Medium Blog](https://blog.thomaspbraun.com/)).
Here's a list of more software: [leafmark](https://leafmark.avarok.net) (PDF to Markdown) ◆ [scribal](https://scribal.avarok.net) (HTML to Markdown) ◆ [perennial](https://perennial.avarok.net) (persistent collections) ◆ [tinto](https://tinto.avarok.net) (terminal colours) ◆ [heic-rs](https://heic-rs.avarok.net) (HEIC codec) ◆ [heapdex](https://heapdex.avarok.net) (indexed priority queue) ◆ [glance](https://glance.avarok.net/) (accessibility checker) ◆ [swath](https://swath.avarok.net) (image processing) ◆ [contourist](https://contourist.avarok.net) (bitmap to SVG tracing) ◆ [figtrim](https://figtrim.avarok.net) (short float formatting) ◆ [hueline](https://hueline.avarok.net) (ANSI to HTML) ◆ [spanwise](https://spanwise.avarok.net) (intervals for Python) ◆ [vtgrid](https://vtgrid.avarok.net) (terminal screen for Python) ◆ [geocrumb](https://geocrumb.avarok.net) (geohashes for Python) ◆ [flintstack](https://flintstack.avarok.net) (flame graphs) ◆ [leaptick](https://leaptick.avarok.net) (time scales and epochs) ◆ [mailslit](https://mailslit.avarok.net) (Outlook .msg files for Python) ◆ [hewstone](https://hewstone.avarok.net) (Terraform files to JSON) ◆ [requote](https://requote.avarok.net) (string quoting and unquoting) ◆ [atlas](https://atlasinference.io) (LLM inference engine) ◆ [dgx-vllm](https://github.com/Avarok-Cybersecurity/dgx-vllm) (vLLM for DGX) ◆ [Citadel Workspace](https://work.avarok.net) (post-quantum workspace) ◆ [Citadel Protocol SDK](https://avarok.net) (post-quantum encryption SDK) ◆ [vortex](https://vortex.avarok.net) (worker pool) ◆ [zstd-rs](https://zstd-rs.avarok.net) (Zstandard codec) ◆ [rsadb](https://rsadb.avarok.net) (Android Debug Bridge client) ◆ [lattice-db](https://avarok-cybersecurity.github.io/lattice-db/) (graph and vector database) ◆ [rillz](https://github.com/Avarok-Cybersecurity/rillz) (small-frame lossless codec) ◆ [geoharness](https://geo.avarok.net) (site build and deploy) ◆ [ccox](https://github.com/Avarok-Cybersecurity/ccox) (code compliance checks) ◆ [atsgate](https://ats.express) (resume scorer)<!-- more-software:end -->
