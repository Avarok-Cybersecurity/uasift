# 09: `./helpers`, `./bot-detection`, `./browser-detection`, `./device-detection`

Each of these subpaths exports plain functions. The signatures are those of the 2.0.11 `.d.ts` files.
Those files are interface and are repeated here. The behaviour comes from black-box probes.

- Section 1 gives the pure functions. A model of sections 1 to 3 agrees with 2.0.11 on every line of
  `golden/detection.jsonl.gz` (23,363 lines).
- Section 5 gives the environment functions, which read browser globals.

## 1. Exports

| Subpath | Exports (in this order) |
|---|---|
| `ua-parser-js/bot-detection` | `isAIAssistant(resultOrUA)`, `isAICrawler(resultOrUA)`, `isBot(resultOrUA)` |
| `ua-parser-js/browser-detection` | `isChromeFamily(resultOrUA)`, `isElectron()`, `isFromEU()`, `isStandalonePWA()` |
| `ua-parser-js/device-detection` | `getDeviceVendor(model)`, `isAppleSilicon(resultOrUA)` |
| `ua-parser-js/helpers` | `getDeviceVendor`, `isAppleSilicon`, `isAIBot`, `isBot`, `isChromeFamily`, `isElectron`, `isFromEU`, `isFrozenUA`, `isStandalonePWA`, `getOutlookEdition` |

- The functions that `helpers` shares with the other subpaths are the **same function objects**. For
  example, `helpers.isBot === require('ua-parser-js/bot-detection').isBot`.
- The `.d.ts` marks those shared functions as deprecated in `helpers`.
- `helpers` adds three functions of its own: `isAIBot`, `isFrozenUA` and `getOutlookEdition`.

`resultOrUA` is either a UA string or a result object. With a string, the function parses it itself,
as described per function. A result object must be a real IResult (IData), because several functions
call the component `is()` method (01-api §4.2).

## 2. Bot detection

### `isBot(resultOrUA)`

- **String:** parse the string with the `Bots` extension (02 §5.1). The result is `true` if
  `browser.type`, lower-cased, is one of `cli`, `crawler`, `fetcher` or `library`.
- **Object:** read `resultOrUA.browser.type` and compare it the same way, case-insensitively. A plain
  object works: `isBot({browser: {type: 'CLI'}})` is `true`.
- Missing input throws a `TypeError`, because the function reads properties of `undefined` or
  `null`. So does an object without `browser`. Examples: `isBot()`, `isBot(null)`, `isBot(5)`,
  `isBot({})`.

### `isAICrawler(resultOrUA)`

- **String:** parse with the `Crawlers` extension. The result is `true` if the lower-cased browser name
  is in list A below.
- **Object:** the same test on `resultOrUA.browser.name`. The object is used as given and is not
  re-parsed with Crawlers. A core-only result therefore never has a crawler name and gives `false`.

List A (AI crawlers, lower case, 53 names):

`ai2bot, amazonbot, anthropic-ai, applebot, applebot-extended, atlassian-bot, bravebot, bytespider, ccbot, chatglm-spider, claude-searchbot, claude-web, claudebot, cloudflare-autorag, cohere-training-data-crawler, coveobot, dataforseobot, deepseekbot, diffbot, facebookbot, firecrawlagent, google-cloudvertexbot, google-extended, google-notebooklm, googleother, googleother-image, googleother-video, gptbot, huggingface-bot, imagesiftbot, kangaroo bot, kimibot, meta-externalagent, meta-webindexer, oai-searchbot, omgili, omgilibot, pangubot, perplexitybot, petalbot, replicate-bot, runpod-bot, sbintuitionsbot, semrushbot-ocob, semrushbot-swa, tiktokspider, timpibot, together-bot, v0bot, velenpublicwebcrawler, webzio-extended, xai-bot, youbot`

### `isAIAssistant(resultOrUA)`

- **String:** parse with the `Fetchers` extension. The result is `true` if the lower-cased browser name
  is in list B.
- **Object:** the same test on `browser.name`.

List B (AI assistants, 8 names):

`chatgpt-user, claude-user, cohere-ai, duckassistbot, gemini-deep-research, mistralai-user, novaact, perplexity-user`

### `isAIBot(resultOrUA)` (helpers only)

`isAIBot` behaves like `isAICrawler`. It does not include list B.

- `isAIBot('GPTBot/1.0')` is `true`.
- `isAIBot('ChatGPT-User/1.0')` is `false`.
- `isAIBot('Googlebot/2.1')` is `false`.

How the lists were found:

- The author parsed every crawler and fetcher name the extensions can produce.
- Each name was tested with `isAICrawler` and `isAIAssistant`.
- The names that tested true are listed above.

## 3. Browser and device predicates on a UA

### `isChromeFamily(resultOrUA)`

- **String:** parse with no extensions. The result is `true` when the engine name is `Blink`. The
  comparison is case-insensitive, through `is`.
- **Object:** `resultOrUA.engine.is('blink')`.
  - A plain object without `is` throws a `TypeError`.

### `getDeviceVendor(model)`

1. If `model` is not a non-empty string, the result is `undefined`.
2. Otherwise, run the core device rules on the synthetic string `droid 9; <model>) chrome/`, with no
   extensions and no length cut.
3. The result is the vendor found. If no vendor is found, or the vendor is `Generic`, the result is
   `undefined`.

Examples: `getDeviceVendor('SM-G991B')` is `"Samsung"`. `getDeviceVendor('watch')` is `undefined`.

The golden file has one line per distinct device model seen in the core corpus: 11,163 lines. The line
has no `out` key when the result is `undefined`.

### `isFrozenUA(ua)` (helpers only)

The result is `true` when `ua` is a string that **starts with** one of Chrome's reduced ("frozen") UA
templates:

```
Mozilla/5.0 (<platform>) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/<digits>.0.0.0 Safari/537.36
Mozilla/5.0 (<platform>) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/<digits>.0.0.0 Mobile Safari/537.36
```

`<platform>` is exactly one of:

- `Windows NT 10.0; Win64; x64`
- `Macintosh; Intel Mac OS X 10_15_7`
- `X11; Linux x86_64`
- `X11; CrOS x86_64 14541.0.0`
- `Fuchsia`
- `Linux; Android 10; K`

The match is case-sensitive. Anything may follow the template. Anything that is not a string gives
`false`.

These platform tokens are the ones the Chromium UA-reduction documentation lists. They agree with all
5,985 string lines in the golden file.

### `isAppleSilicon(resultOrUA)`

1. **The OS must be macOS.**
   - A string is parsed with no extensions, and the result's `os.is('macos')` must hold.
   - A result object's `os.is` is used. A plain object without `is` throws a `TypeError`.
   - Any other OS gives `false`: Windows, Linux and iPad UAs give `false`.
2. **Then WebGL is queried.**
   1. `document.createElement('canvas')`.
   2. `getContext('webgl2')`, else `getContext('webgl')`, else `getContext('experimental-webgl')`.
   3. `getExtension('WEBGL_debug_renderer_info')`.
   4. `getParameter(<that extension>.UNMASKED_RENDERER_WEBGL)`.
3. **The return value** is the result of matching the renderer string against "Apple M followed by
   one digit", case-insensitively. That is a one-element match array or `null`. **It is not a
   boolean.**

| Renderer string | Return |
|---|---|
| `Apple M1` | `["Apple M1"]` |
| `Apple M2 Pro` | `["Apple M2"]` |
| `ANGLE (Apple, ANGLE Metal Renderer: Apple M3 Max, Unspecified Version)` | `["Apple M3"]` |
| `apple m3` | `["apple m3"]` |
| `Apple M10` | `["Apple M1"]` |
| `Apple GPU`, `Apple M`, `AppleM1`, `Apple A15`, `Intel Iris Pro` | `null` |

When there is no `document`, as in Node, or no WebGL context, the result is `false`.

The golden file records `!!isAppleSilicon(ua)` in Node, which is always `false`.

## 4. `getOutlookEdition(name, version)` (helpers only)

| Condition (`name` compared lower-cased) | Result |
|---|---|
| `name` is falsy (`undefined`, `''`) | `name`, unchanged |
| `macoutlook`, version falsy | `name` |
| `macoutlook`, first `.` part of version parses (parseInt) to 16 or more | `"Outlook for Mac (Modern)"` |
| `macoutlook`, otherwise | `"Outlook for Mac (Legacy)"` |
| `outlook` or `microsoft outlook`, version falsy | `name` |
| as above, major (`Number` of the first `.` part) is 16 and `Number` of the third part is 10000 or more | `"Outlook 365 / 2019+ (Modern)"` |
| as above, major 16 otherwise (including a missing third part) | `"Outlook 2016 (MSI / Volume License)"` |
| major 15 | `"Outlook 2013"` |
| major 14 | `"Outlook 2010"` |
| major 12 | `"Outlook 2007"` |
| major below 12 | `"Outlook (Legacy)"` |
| any other major (13, 17 and above, `NaN`) | `name` |
| any other name | `name` |

Note that `Number` is used for the Windows Outlook parts and `parseInt` for macOutlook. So
`"16.0.10827x"` gives the 2016 text (`Number("10827x")` is `NaN`), while macOutlook `"16x"` counts as
16.

The golden file has 230 `getOutlookEdition` lines. They cover names in several spellings and cases,
against versions on both sides of every boundary.

## 5. Environment functions (no arguments)

All three return `false` in Node when there is no `window` global, unless stated otherwise.

### `isElectron()`

This is `true` when `process.versions.electron` is set. `window` is not needed for this. A UA string
containing `Electron/` does not count.

### `isStandalonePWA()`

- With no `window`, the result is `false`.
- With a `window`:
  1. Call `window.matchMedia('(display-mode: standalone)')`.
  2. The result is `true` if `.matches` is true, or if `navigator.standalone` is true. The
     `navigator.standalone` check covers iOS.
- If `window` exists but `matchMedia` is missing, a `TypeError` is thrown, even when
  `navigator.standalone` is true.

### `isFromEU()`

- With no `window`, the result is `false`.
- Otherwise, the result is `true` when `Intl.DateTimeFormat().resolvedOptions().timeZone` is one of
  these 38 zone names. The list was checked against every zone that Node 22's
  `Intl.supportedValuesOf('timeZone')` reports:

`America/Cayenne, America/Guadeloupe, America/Marigot, America/Martinique, Asia/Famagusta, Asia/Nicosia, Atlantic/Azores, Atlantic/Canary, Atlantic/Madeira, Europe/Amsterdam, Europe/Athens, Europe/Berlin, Europe/Bratislava, Europe/Brussels, Europe/Bucharest, Europe/Budapest, Europe/Copenhagen, Europe/Dublin, Europe/Helsinki, Europe/Lisbon, Europe/Ljubljana, Europe/Luxembourg, Europe/Madrid, Europe/Malta, Europe/Mariehamn, Europe/Paris, Europe/Prague, Europe/Riga, Europe/Rome, Europe/Sofia, Europe/Stockholm, Europe/Tallinn, Europe/Vienna, Europe/Vilnius, Europe/Warsaw, Europe/Zagreb, Indian/Mayotte, Indian/Reunion`

Examples:

- `Europe/London`, `Europe/Zurich`, `Europe/Oslo`, `Europe/Monaco`, `Europe/Gibraltar`,
  `Europe/Busingen` and `Arctic/Longyearbyen` give `false`.
- `CET`, `EET` and `WET` give `true`, because ICU resolves them to Brussels, Athens and Lisbon.

## 6. `withFeatureCheck()` (01-api §4.5)

`withFeatureCheck()` is synchronous. It returns the object it was called on, possibly changed.

It only does anything when `window.navigator.userAgent` exists and **equals the result's `ua`**. The
global `navigator` on its own is ignored. When those conditions hold, it applies these refinements in
place:

| Condition | Change |
|---|---|
| `navigator.brave.isBrave` is a function | `browser.name` becomes `"Brave"` |
| `device.model` is `"Macintosh"`, `navigator.standalone` is defined, and `navigator.maxTouchPoints > 2` | `device.model` becomes `"iPad"`, `device.type` becomes `"tablet"` |
| `device.type` is undefined and `navigator.userAgentData.mobile` is true | `device.type` becomes `"mobile"` |
| `os.name` is undefined and `navigator.userAgentData.platform` is a non-empty string | `os.name` becomes that platform |

A plain parse never applies these. `UAParser().withFeatureCheck()` with a different explicit UA
changes nothing.

## 7. Golden line formats (`golden/detection.jsonl.gz`)

| `fn` | Line | How `out` was produced in Node |
|---|---|---|
| `string` | `{ua, src, fn, out:{isBot, isAICrawler, isAIAssistant, isChromeFamily, isFrozenUA, isAppleSilicon}}` | Each function was called with the UA string. `isAppleSilicon` is recorded as `!!result`. |
| `result` | `{ua, src, fn, out:{isBot, isAICrawler, isAIAssistant, isChromeFamily}}` | Each function was called with `UAParser(ua)`, which has no extensions. |
| `getDeviceVendor` | `{model, fn, out?}` | `getDeviceVendor(model)`. `out` is absent when the result is `undefined`. |
| `getOutlookEdition` | `{fn, name, version, out?}` | `getOutlookEdition(name, version)`. `out` is absent when the result is `undefined`. |

Counts:

- The `string` and `result` lines come from 5,985 distinct UAs, one pair per UA. Those UAs are every
  UA in the extensions corpus, plus every tenth core corpus UA.
- There are 11,163 `getDeviceVendor` lines.
- There are 230 `getOutlookEdition` lines: 10 names times 23 versions.

## Not determined

- `isAppleSilicon` when `getExtension` returns `null` (WebGL present, extension blocked). The author
  expects `false` or a `TypeError`, but did not probe it.
- `isFromEU` on runtimes whose ICU reports a zone name that Node 22 does not, for example a renamed
  alias.
