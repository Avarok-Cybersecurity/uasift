# uasift behaviour specification (target: ua-parser-js 2.0.11)

This directory is the complete behavioural specification for `@avarok/uasift`. It is a drop-in
replacement for npm `ua-parser-js@2.0.11`, which is licensed AGPL-3.0-or-later. uasift is licensed
MIT OR Apache-2.0 and is written as a clean-room reimplementation.

The specification was written by a separate author. That author:

- read only the 2.0.11 documentation, README, CHANGELOG and type declarations;
- treated 2.0.11 as a black box, calling it and recording inputs and outputs;
- read the permissively licensed predecessors and data sets listed in `SOURCES.md`.

No 2.0.x implementation file was opened.

Everything about 2.0.11 written here is either an observation (an input and the output it produced) or
a rule the author wrote down to explain those observations. When this document gives a pattern for a
new or changed rule, the author wrote that pattern to fit the probes. It is not taken from 2.0.11.

## How the specification is built

The core is specified as a baseline plus a catalogue of differences.

- **Baseline:** `ua-parser-js@1.0.42`, MIT. The file is `src/ua-parser.js` in the npm tarball, and
  SOURCES.md gives its checksum. You may open and use this file directly.
  - We chose 1.0.42 over 2.0.0-alpha.3 because it is later. It already contains many of the device
    and OS fixes that alpha.3 lacks, so the catalogue of differences is shorter.
  - Where alpha.3 (MIT) is the better reference, the text says so. This covers the extension objects,
    the shape of the result objects and the enums.
- **References to baseline rules:** an unchanged rule is cited by its line number in 1.0.42
  `src/ua-parser.js` and its trailing comment, for example "1.0.42 L322 (Twitter)". The spec does not
  quote it.
- **Changed and new rules:** each is listed in the catalogue for its component, with a rule ID.
  - **V2-B** browser (03-browser.md)
  - **V2-E** engine (04-engine.md)
  - **V2-O** OS (05-os.md)
  - **V2-D** device (06-device.md)
  - **V2-C** CPU (07-cpu.md)
  - **X-** extensions (02-extensions.md)

  Every entry gives a rule, where it sits in the ordered list, and examples.

The author built the catalogue by implementing it as a lab model and checking that model against
2.0.11 until no field differed on the whole corpus. The "Agreement" sections report the results.

| Golden file | Result |
|---|---|
| extensions | the model and 2.0.11 agree on every field of every line |
| client-hints | agree on every field of every line |
| detection | agree on every field of every line |
| core, 32,614 corpus lines | agree on every field of every line |
| core, 8,002 probe lines | agree on every field of every line |
| core, 18,000 fuzz lines | 6 lines still differ (99.97%) |

The 6 differing fuzz lines are listed below. Their expected values in the golden file are correct,
because they are 2.0.11's outputs. Only the explanatory rules for them are missing. uasift must still
match them.

Residual core fuzz UAs (the lab model differs on these; each is a literal golden `ua`):

1. `466_1_2) (sabayon 10.0) (instagram/vr123) ( sun4 5.0) (zalo-10.0`
2. `LG-GU290f/V10f Teleca/Q7.0 Profile/MIDP-2.1 Configuration/CLDC-1.1 Novarra-Vis( opt/_r123ion/8.0`
3. `Mozilla/5.0 (Windows; U; Windows NT 5.1; en-US; rv:1.0.2) Gecko/2002( opt/_11120 Netscape/7.01`
4. `netcast._11lg- 17_0`
5. `Mozilla/5.0 (X11; U; FreeBSD i386; en-US; rv:1.7) Gecko/200408; aix r123)07 Firefox/0.9.3`
6. `6./1_2 opt/_120.0.0.02-8;10.035/v11`

Lines 2, 3 and 6 are the `( opt/_` case in 03 "Not determined". The fields involved are:

- browser name, version and major: 4 lines;
- os.name: 1;
- device type, vendor and model: 1.

### Known gaps (upstream test data)

The upstream 2.0.11 test data can be run in CI (SOURCES §4). Judged against 2.0.11, a model of this
spec differs on 63 of its 2,075 cases (97.0%).

The upstream file names that still contain a differing case are:

- **device:** `_others`, `anbernic`, `apple`, `blu`, `facebook`, `google`, `hmd`, `huawei`, `lg`,
  `nothing`, `oneplus`, `oppo`, `philips`, `samsung`, `sony`, `t-mobile`, `tcl`, `tecno`, `valve`,
  `vizio`, `xiaomi`;
- **os:** `aix`, `firefox-os`, `ios`, `steamos`, `vegaos`, `webos`, `windows`;
- **browser:** `ucbrowser`, `whatsapp`;
- **cpu:** `cpu-all`;
- **extensions:** `crawler`, `email`, `inapp`, `vehicle`.

These cases contain rules that the author's own probes did not reach. Closing them needs more
black-box probing of those vendors and names.

## Files

| File | Content |
|---|---|
| 01-api.md | Every export of every subpath, call forms, result objects, errors, and the enums |
| 02-extensions.md | Regex-map format, merge order, `useExtension`, and each of the ten built-in extension objects, as alpha.3 plus differences, with generated tables and examples |
| 03-browser.md | Browser rules: baseline plus differences |
| 04-engine.md | Engine rules |
| 05-os.md | OS rules |
| 06-device.md | Device rules |
| 07-cpu.md | CPU rules |
| 08-client-hints.md | `withClientHints()` from HTTP headers and from `navigator.userAgentData` |
| 09-helpers-and-detection.md | `./helpers`, `./bot-detection`, `./browser-detection`, `./device-detection` |
| 10-cli.md | The `ua-parser-js` command-line program |
| 11-performance.md | What the 2.0.11 documentation claims about speed and size (claims only) |
| SOURCES.md | Every source consulted, with versions and licences; how to run the upstream test suite in CI |
| golden/ | Black-box outputs of 2.0.11 used as acceptance tests (format below) |

## Golden files

All golden files are gzip-compressed JSON Lines, one object per line. Every value in them is a
2.0.11 output recorded by the spec author.

The parse output is written as:

`out = {browser:{name,version,major,type}, engine:{name,version}, os:{name,version}, device:{type,vendor,model}, cpu:{architecture}}`

A key whose value is `undefined` is left out.

| File | Lines | What each line is |
|---|---|---|
| core.jsonl.gz | 58,616 | `{ua, src, out}`: `UAParser(ua)` with no extensions. 32,614 corpus lines, 8,002 probe lines and 18,000 fuzz lines |
| extensions.jsonl.gz | 93,216 | `{ua, src, ext, out}`: `new UAParser(<ext>)` with `setUA(ua)`. 53,216 corpus, MIT-test and crafted lines, and 40,000 fuzz lines |
| detection.jsonl.gz | 23,363 | one predicate result per line. The line formats are in 09-helpers-and-detection.md §7 |
| client-hints.jsonl.gz | 6,418 | `{src, headers, out}`: `UAParser(headers).withClientHints()` in Node |
| enums.json | n/a | the exact export of `ua-parser-js/enums` |

The `ext` field in extensions.jsonl.gz is one of the following:

- the name of one of the ten exported extension objects;
- `cli`: the array the CLI uses, `[Bots, Emails, ExtraDevices, InApps, Vehicles]`;
- `all`: an array of all ten objects in export order, `[Bots, CLIs, Crawlers, ExtraDevices, Emails, Fetchers, InApps, Libraries, MediaPlayers, Vehicles]`.

`src` records where the UA came from:

- `uap-core:<file>`: ua-parser/uap-core at commit `73e7340c3ed8055051607b296bf46ead7aa5f19e`, Apache-2.0;
- `crawler-user-agents`: monperrus/crawler-user-agents, MIT;
- `intoli`: the intoli `user-agents` package, BSD-2;
- `top-user-agents`: MIT;
- `docs:<page>`: example strings shown on docs.uaparser.dev;
- `uapjs-<tag>:<file>`: test UAs from the MIT-licensed ua-parser-js repository at tags `1.0.42` and
  `2.0.0-alpha.3`;
- `probe:<topic>` (core): strings the author wrote in the second probing round. Each topic is a vendor
  or OS name, chosen from the upstream test file names (SOURCES §3).
- `fuzz:<seed>` (core): token-recombination strings. The author's generator splices fragments of
  corpus UAs together, with a fixed seed, to reach rule-order corners. They are not real UAs.
- `fuzz-ext:7:<Name>` (extensions): the same idea, seeded with 7, with extension name tokens mixed in;
- `crafted` (extensions): strings the author wrote to hit specific extension rules.

The UA strings are test inputs, not code.

**Acceptance bar.** uasift must match every golden line field for field, including the 6 residual fuzz lines. Missing keys must stay
missing. An empty string is not the same as a missing value.

## Version

Every behaviour described here is that of `ua-parser-js@2.0.11`, which reports `UAParser.VERSION === "2.0.11"`.
The runtime was Node 22 (v22.23.2) on macOS. The black-box probes were run on 2026-12-25.

## Reading order

1. Read 01-api to learn the object model.
2. Read 02-extensions to learn the regex-map engine. The core uses the same engine.
3. Read 03 to 07 together with 1.0.42 `src/ua-parser.js` open.
4. Read 08 and 09 for client hints and the helper functions, which are built on the core.

"Not determined" items are listed at the end of each file. Each is a behaviour the author could not
pin down from the permitted sources.
