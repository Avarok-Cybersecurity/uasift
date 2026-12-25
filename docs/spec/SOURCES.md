# SOURCES

This file lists every source the spec author consulted, with its version, licence and how it was used.
It also explains how to run the upstream 2.0.11 test data in CI without committing it.

## 1. The target (black box only)

| Item | Value |
|---|---|
| Package | `ua-parser-js@2.0.11` (npm), licence `AGPL-3.0-or-later`, published 2026-12-08 |
| Tarball shasum | `2fb8dbcb7d9642c326089fd74451e18723ea9772` |
| What was read | `README.md`, `CHANGELOG.md`, every `.d.ts` file (all subpaths), `package.json` metadata |
| What was run | the public API of every subpath, and `script/cli.js` as a command |
| What was never opened | any implementation file of 2.0.11, or of any 2.0.0-beta, rc or 2.0.x release: `src/**/*.js`, `src/**/*.mjs`, `dist/*.js` |
| Documentation | docs.uaparser.dev: 392 pages, captured 2026-12-25 and read as text. The page URLs start at `https://docs.uaparser.dev/`. Each page cited in the spec is named by its path, for example `api/main/overview` or `info/browser/name/brave`. |
| Issues | github.com/faisalman/ua-parser-js issues, read for context only |

The runtime was Node v22.23.2 on macOS (darwin). Every 2.0.11 output in `golden/` was produced with it.

## 2. Permissive sources (may be read and used directly)

| Source | Version | Licence | Use in the spec |
|---|---|---|---|
| `ua-parser-js` | 1.0.42, published 2026-12-03, npm shasum `ac012c8667a0f2607bc67a5a12621fcd11cabf34` | MIT | **Core baseline.** `src/ua-parser.js` has sha256 `2927d75d18d1e666027f5d6762f73b3a99639d4676e7f464a862873d6eafe2f6`. Rules are cited by its line numbers ("1.0.42 L…"). |
| `ua-parser-js` | 2.0.0-alpha.3, published 2023-08-17, npm shasum `86c8d6fc671e98bba6a0ff1fc1950857020dcacc` | MIT | Baseline for the extension objects, the 2.x object model and the enums (02, 01). This is the last 2.x pre-release before the licence changed to AGPL at 2.0.0-beta.1, published 2023-10-05. |
| `ua-parser-js` | 1.0.36 | MIT | Consulted for history. Not cited. |
| `ua-parser-js` GitHub repository, tags `1.0.42` and `2.0.0-alpha.3`, folder `test/` | at those tags | MIT (`license.md` at each tag) | Their test UAs, 1,253 distinct strings, were fed to 2.0.11. The outputs are in `golden/` (`src` = `uapjs-<tag>:<file>`). |
| ua-parser/uap-core | commit `73e7340c3ed8055051607b296bf46ead7aa5f19e` | Apache-2.0 | UA strings from `tests/*.yaml` and `test_resources/*.yaml`, used as inputs to 2.0.11 (`src` = `uap-core:<file>`). |
| monperrus/crawler-user-agents | npm `crawler-user-agents@1.99.0` | MIT | Crawler UA strings used as inputs (`src` = `crawler-user-agents`). |
| intoli `user-agents` | npm `user-agents@2.1.285` | BSD-2-Clause | UA strings used as inputs (`src` = `intoli`). |
| `top-user-agents` | npm `top-user-agents@2.1.152` | MIT | UA strings used as inputs (`src` = `top-user-agents`). |
| `detect-europe-js` 0.1.2, `is-standalone-pwa` 0.1.1, `ua-is-frozen` 0.1.2 | npm | MIT | Runtime dependencies of 2.0.11 (11 §2). Only their names, versions and licences were read. 09 specifies their behaviour from black-box probes. |
| W3C / WICG User-Agent Client Hints | current editor's draft | W3C | Header names and `getHighEntropyValues` (08). |
| MDN Web Docs | current | CC-BY-SA 2.5 | `Sec-CH-UA-*` header semantics, `navigator.userAgentData` (08). |
| Chromium "User-Agent Reduction" documentation | current | CC-BY 4.0 | The reduced UA platform tokens (09, `isFrozenUA`). |

### Apache-2.0 attribution (uap-core)

Part of the golden corpus is input strings taken from **ua-parser/uap-core**:

- Copyright 2009 Google Inc. and the uap-core contributors.
- Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0).
- The strings are used unchanged, as test inputs. The expected outputs next to them are not
  uap-core's: they were recorded from ua-parser-js 2.0.11.
- If uasift redistributes `golden/`, it must keep this notice and ship a copy of the Apache-2.0
  licence text.

## 3. Strings written by the spec author

The following are the author's own test inputs, written for black-box probing:

- `fuzz:<seed>`
- `fuzz-ext:7:<Name>`
- `crafted`
- `probe:<topic>`
- the inputs in 08 and 09

Some `probe:` strings are built from public device model codes, for example `T790Y`, `XQ-DQ72` and
`REVVL 6`. Each is a single token.

The probing for `probe:` lines worked as follows:

- The author knew only the **file names** of the upstream test folder. For example,
  `test/data/ua/device/tcl.json` names a vendor (§4).
- From those names, the author chose vendors and OS names to probe, using inputs the author wrote.
- The contents of the upstream test files were not used to write the rules.

## 4. Upstream test suite (AGPL): run in CI only, never commit

The 2.0.11 repository's test data can be used as an extra acceptance check. It must be fetched at
build time and never committed, vendored or copied into this repository. Only file paths and data
**shapes** are described here.

### 4.1 Fetch

Pin the tag `2.0.11`. Fetch either of these into a throw-away directory outside the source tree, such
as `$RUNNER_TEMP/ua-upstream`:

- the tag tarball: `https://codeload.github.com/faisalman/ua-parser-js/tar.gz/refs/tags/2.0.11`,
  extracting only `ua-parser-js-2.0.11/test/data`;
- or the git tree listing: `gh api repos/faisalman/ua-parser-js/git/trees/2.0.11?recursive=1`.

Delete the directory when the job ends. Add the path to `.gitignore` as a safeguard.

### 4.2 Data files and shapes

| Path under `test/data/` | Shape | How to evaluate |
|---|---|---|
| `ua/browser/*.json` (165 files) | array of `{desc, ua, expect:{name?, version?, major?, type?}}` | `new UAParser(ua).getBrowser()` |
| `ua/device/*.json` (67 files) | array of `{desc, ua, expect:{vendor?, model?, type?}}` | `getDevice()` |
| `ua/os/*.json` (88 files) | array of `{desc, ua, expect:{name?, version?}}` | `getOS()` |
| `ua/cpu/cpu-all.json` | array of `{desc, ua, expect:{architecture}}` | `getCPU()` |
| `ua/engine/engine-all.json` | array of `{desc, ua, expect:{name?, version?}}` | `getEngine()` |
| `ua/extension/<name>.json` | array of `{desc, ua, expect:{...}}` | `new UAParser(ua, <Extension>).getResult()`. If `expect` has `vendor` or `model`, compare the `device` component; otherwise compare `browser`. |
| `ua-ch/headers.js` | CommonJS module exporting an array of `{desc, headers, expect:{browser:{...}}}` | `UAParser(headers).withClientHints()`, comparing each component in `expect` |

Extension file to extension object:

| File | Extension |
|---|---|
| `cli` | `CLIs` |
| `crawler` | `Crawlers` |
| `email` | `Emails` |
| `extra-devices` | `ExtraDevices` |
| `fetcher` | `Fetchers` |
| `inapp` | `InApps` |
| `library` | `Libraries` |
| `mediaplayer` | `MediaPlayers` |
| `vehicle` | `Vehicles` |

Comparison rules:

- Compare only the keys present in `expect`, with strict equality.
- The string `"undefined"` in `expect` means the value must be `undefined`. This sentinel appears in
  the data.

### 4.3 Judge against 2.0.11, not against `expect`

With the rules above, **2.0.11 itself fails 14 of the 2,075 cases**: 12 in `mediaplayer` and 2 in
`extra-devices`. The upstream harness may compare differently. Its code was not read.

So the CI job should install `ua-parser-js@2.0.11` as a throw-away reference, in the same temporary
directory and never as a dependency, and judge each case like this:

- if 2.0.11 meets `expect`, uasift must meet `expect`;
- otherwise, uasift must return exactly what 2.0.11 returns for the compared keys.

### 4.4 Known result for the lab model of this spec

Judged as in §4.3, the author's lab model differs from 2.0.11 on **63 of 2,075** upstream cases
(97.0% agreement). Before the second probing round (SOURCES §3) it differed on 133:

| Group | Cases that differ |
|---|---|
| device | 40 |
| os | 12 |
| browser | 3 |
| cpu | 2 |
| crawler | 2 |
| email | 2 |
| inapp | 1 |
| vehicle | 1 |
| engine, cli, fetcher, library, mediaplayer, extra-devices, ua-ch | 0 |

The author could not find the rules behind these cases from the permitted sources. The file names
that still have failures are listed in README "Known gaps". uasift should treat this CI job as a
report to improve against. It should not block a release on it until the gaps are closed by further
black-box probing.
