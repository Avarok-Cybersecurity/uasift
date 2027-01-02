# 11: Performance and footprint

This file lists only what 2.0.11's own documentation and package metadata claim, plus file sizes
measured from the published tarball. It sets no performance requirement beyond the behaviour in the
rest of the spec.

## 1. Claims in the 2.0.11 documentation

These are paraphrased. SOURCES.md lists the URLs and the date each page was captured.

| Source | Claim (paraphrased) | What it means for uasift |
|---|---|---|
| docs.uaparser.dev home page | Feature tile "Minimal Footprint": the library keeps an app fast. | No figure is given, so there is nothing to match. |
| docs.uaparser.dev "Why UAParser.js?" | The core is small and has no dependencies. Unit, type, lint, end-to-end and fuzz tests guard against ReDoS. | uasift must not be open to catastrophic backtracking. A Rust `regex`-crate engine (linear time) meets this by construction. |
| docs.uaparser.dev API overview (`UAParser`) | Any UA longer than 500 characters is cut, for stable speed and to reduce ReDoS risk. | This is the 500-unit cut in 01-api §3. It is observable behaviour and must be kept. |
| CHANGELOG 2.0.10 | A ReDoS issue was fixed by limiting the length of Client Hints input (CVE-2026-48125). | Each cleaned client-hint value is cut to 500 (08 §2.1). The synthetic CPU and model strings are not cut. |
| CHANGELOG 2.0.11 | A ReDoS issue was fixed in the Archos device and Naver in-app browser rules (GHSA-xmcr-vgrj-vxj8). | No behaviour to copy beyond the rules in 06 and 02. |

The documentation gives no throughput, latency or memory figures for 2.0.11, and no benchmarks to
compare against.

## 2. Package metadata (npm registry, `ua-parser-js@2.0.11`)

| Item | Value |
|---|---|
| tarball shasum | `2fb8dbcb7d9642c326089fd74451e18723ea9772` |
| integrity | `sha512-psggL9R6FzKvSinyTHEMZZWqFFqmcEidWD38AJm6/Axk0TUyrIyeK/MKUhZCf/2xCVRqAgr1fBNspE1bxmUTyg==` |
| unpacked size | 1,327,732 bytes in 211 files |
| runtime dependencies | `detect-europe-js ^0.1.2`, `is-standalone-pwa ^0.1.1`, `ua-is-frozen ^0.1.2` (all MIT). They back `isFromEU`, `isStandalonePWA` and `isFrozenUA` (09). |
| `engines` | `node: "*"` |

The "dependency-free core" claim refers to the main module. The three dependencies are used only by
the helper and detection subpaths.

## 3. Measured file sizes (bytes)

Only sizes were taken. No file content was opened.

| File | Raw | gzip -9 |
|---|---|---|
| CommonJS main module (`src/main/ua-parser.js`) | 78,538 | 19,891 |
| browser bundle (`dist/ua-parser.min.js`) | 37,254 | 13,753 |

These figures are a reference point for uasift's own size budget, which is the implementer's
decision. A wasm core plus JS glue is likely to be bigger than 13.7 KB gzip. If so, the README should
say so plainly rather than claim a smaller footprint.

## 4. Suggested benchmark protocol (not a 2.0.11 claim)

To compare uasift with 2.0.11 fairly:

- Use the 32,614 corpus UAs in `golden/core.jsonl.gz` (rows whose `src` starts with neither `fuzz` nor `probe:`).
- Time three cases in the same process after warm-up:
  1. `new UAParser(ua).getResult()`;
  2. `UAParser(ua, Bots)`;
  3. `UAParser(headers).withClientHints()`, using the lines of `golden/client-hints.jsonl.gz`.
- Report median ns per UA and its spread.
- Run on an idle machine, single-threaded, with at most 4 concurrent jobs.
