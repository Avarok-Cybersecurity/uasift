# Compatibility with ua-parser-js 2.0.11

Every public function, method, static, subpath export and CLI flag of `ua-parser-js@2.0.11`,
and how `@avarok/uasift` matches it. **Same** means the same results, the same errors (type and
message) and the same object shape. Each row names the test that proves it; `golden` is
`test/golden.test.js`, which replays all four files of `docs/spec/golden/` through the npm API.
Every test file under `test/` was also run against the installed 2.0.11 (through a shim
package of the same name), so the tests are themselves checked against the original.

How the parsing results are checked: [design/04-proof.md](design/04-proof.md).

## Differences

| # | Item | 2.0.11 | uasift | Proof |
|---|---|---|---|---|
| D1 | Method identity | Each result and component has its own prototype object | One prototype per kind, shared: `UAParser(a).browser.is === UAParser(b).browser.is`. Layout, enumerability, order and `constructor.name` (`IData`) are the same | api-shape: "the constructor is IData…" |
| D2 | Contents of built-in extension objects | Arrays of real regexes and props | The same keys, frozen, each `[markers, []]`: two-element regex maps whose regex list is an opaque marker that uasift's own engine runs. They compose with your own maps as 2.0.11's do (precedence, interleaving), but reading or editing their regexes does not give 2.0.11's regexes | extensions-engine: "built-in objects…" |
| D3 | Browser bundles | `dist/ua-parser.min.js`, `dist/ua-parser.pack.js`, the `window.UAParser` global, jQuery and Zepto plugins | Not shipped. uasift is an npm package (CJS and ESM) for Node and bundlers | none (absent) |
| D4 | `isAppleSilicon` with a renderer that is neither a string nor a `String` object | Calls the value's own `match` method | `false`. WebGL renderers are always strings | helpers: "isAppleSilicon…" |
| D5 | `VERSION` | `"2.0.11"` | `"2.0.11"`: the interface version, kept so that code that checks it keeps working. The package's own version is in `package.json` (`0.1.0`) | api-shape: "statics hold the exact values…" |
| D6 | Results for some strings | | 41 of 26,567 real user agents that the specification was not written from give another result in at least one field, all [listed](../compat/corpus/differences.json); so do 62 of the 2,127 cases of 2.0.11's own test data, 40 of them device models | `compat/corpus/run.mjs`, `compat/run-upstream-suite.sh` |

What the 41 have in common: nine name Opera Touch where 2.0.11 says WebKit, thirteen keep the last
letters of a version of Aloha Browser (`2.5.1b2` for `2.5.1`), six are written `iPhone OS/` with a slash
and get no iOS version, and the rest are single devices.

The Rust crate gives the same results as the npm package. What it leaves out is in
[design/01-interface.md](design/01-interface.md#the-crate).

## The UAParser function (`.`)

| Item | Status | Proof |
|---|---|---|
| `UAParser(ua?, extensions?, headers?)` with and without `new`, every argument form of spec 01 §3 | Same | api-forms (first eight tests) |
| UA normalisation: leading whitespace, 500 code units, header, `window.navigator.userAgent` captured at load | Same | api-forms: "the UA loses…"; client-hints: "the UA falls back…" |
| Headers object or `Headers` instance; case, arrays, empties | Same | api-forms: "headers: case-insensitive…" |
| `UAParser.VERSION`, `BROWSER`, `CPU`, `DEVICE`, `ENGINE`, `OS`, `UAParser.UAParser` (CJS) | Same, in the same order (D5) | api-shape: first two tests |
| ESM `UAParser` named export, no default | Same | api-shape: "the ESM entry…" |
| `getUA()`, `setUA()`, `getResult()`, `getBrowser()`, `getCPU()`, `getDevice()`, `getEngine()`, `getOS()`, `useExtension()` | Same: own properties in this order, results are snapshots, setters return the instance | api-shape: "an instance owns nine methods…", "getResult and getters…" |
| Errors: `regex[(j++)].exec is not a function`, `q[3].call is not a function`, `q[3].apply is not a function`, `match.replace is not a function`, `Cannot read properties of null (reading 'length')`, the concat errors at construction | Same (messages and types) | extensions-engine: "errors with the exact messages…" |

## Result objects

| Item | Status | Proof |
|---|---|---|
| Own keys and order, `undefined` keys present, `JSON.stringify` output | Same | api-shape: "a result has six own keys…"; golden |
| `is(value)` | Same | api-forms: "is() follows the table…" |
| `toString()` | Same | api-forms: "toString joins…" |
| `then(cb)` and `await` | Same | api-forms: "then() hands a shallow copy…", "await on a result…" |
| `getItem()` | Same keys (`itemType`, `ua`, `uaCH`, `rgxMap`, `data`) | api-shape: "getItem returns a record…" |
| `withClientHints()` from headers | Same, in place | client-hints (first eight tests); golden client-hints |
| `withClientHints()` from `navigator.userAgentData` (Promise) | Same | client-hints: "navigator.userAgentData…", "navigator formFactors…" |
| `withFeatureCheck()` | Same | client-hints: "withFeatureCheck applies only…" |
| Prototype layout | Same, but shared (D1) | api-shape: "the constructor is IData…", "for...in lists…" |

## `./enums`

| Item | Status | Proof |
|---|---|---|
| `BrowserName`, `BrowserType`, `CPUArch`, `DeviceType`, `DeviceVendor`, `EngineName`, `OSName`, `Extension` and the aliases `Browser`, `CPU`, `Device`, `Vendor`, `Engine`, `OS` | Same values and key order; aliases are the same objects; frozen | golden: "enums equal golden/enums.json…"; api-shape: "every subpath…" |

## `./extensions`

| Item | Status | Proof |
|---|---|---|
| `Bots`, `CLIs`, `Crawlers`, `ExtraDevices`, `Emails`, `Fetchers`, `InApps`, `Libraries`, `MediaPlayers`, `Vehicles` | Same results and keys (D2 for their contents) | golden extensions (each object, `cli` and `all`); extensions-engine: "built-in objects…" |
| Your own regex maps, mixed with built-ins | Same: the engine of spec 02, interleaved in precedence order | extensions-engine (all tests) |

## `./helpers`, `./bot-detection`, `./browser-detection`, `./device-detection`

| Item | Status | Proof |
|---|---|---|
| `isBot`, `isAICrawler`, `isAIAssistant` | Same | helpers: "isBot…", "AI crawler…"; golden detection |
| `isAIBot` (helpers) | Same | helpers: "AI crawler…"; golden detection |
| `isChromeFamily` | Same | helpers: "isChromeFamily…"; golden detection |
| `isElectron`, `isFromEU`, `isStandalonePWA` | Same, the globals read when called | helpers: "environment functions…", "isFromEU…" |
| `getDeviceVendor` | Same | helpers: "getDeviceVendor"; golden detection |
| `isAppleSilicon` | Same, except D4 | helpers: "isAppleSilicon…" |
| `isFrozenUA`, `getOutlookEdition` | Same | helpers: "isFrozenUA", "getOutlookEdition…"; golden detection |
| helpers functions are the same objects as the detection subpaths' | Same | helpers: "helpers shares function objects…" |

## CLI (`bin`: `ua-parser-js`, and `uasift`)

| Item | Status | Proof |
|---|---|---|
| `ua-parser-js <ua>...` (one parser, `setUA` per argument, 4-space JSON) | Same | cli: "arguments mode…" (two tests) |
| no argument | Same: exits 1 | cli: "no argument exits 1" |
| `-h`, `--help` | Same | cli: "help prints…" |
| `-i`, `--input-file` | Same: readline lines, the output format, the errors | cli: "file mode…" (three tests) |
| `-o`, `--output-file` | Same: the four status lines | cli: "file mode with -o…" |
| unknown options and positionals in file mode | Same `parseArgs` errors | cli: "file mode: option errors…" |
| relative paths | Same quirk: resolved against the folder holding the CLI script, not the working directory (spec 10) | cli: "relative paths resolve against the script folder" |

## Types

uasift ships its own declarations (`js/*.d.ts`, written from spec 01 and 09). `tsc --strict`
compiles `test/types/usage-cjs.ts` and `usage-esm.mts`, which use every export
(`npm run check:types`).
