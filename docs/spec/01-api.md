# 01: Public API of ua-parser-js 2.0.11

Every statement in this file was observed by calling 2.0.11 under Node 22, unless it says it comes
from the `.d.ts` declarations or the documentation. The probe log is kept in the spec author's lab.
Names, signatures, error messages and enum values are interface, so they are given verbatim.

## 1. Package layout and module shapes

`package.json` declares `"type": "commonjs"` and `"bin": "./script/cli.js"`. It has three runtime
dependencies, all MIT: `detect-europe-js ^0.1.2`, `is-standalone-pwa ^0.1.1` and `ua-is-frozen ^0.1.2`.

The subpaths below are declared in `exports`. Each has `require`, `import` and `types` conditions.

| Subpath | CommonJS `require()` | ESM `import * as m` |
|---|---|---|
| `.` | the `UAParser` function itself | the single named export `UAParser`; there is no default export |
| `./enums` | object: Browser, CPU, Device, Vendor, Engine, OS, BrowserName, BrowserType, CPUArch, DeviceType, DeviceVendor, EngineName, OSName, Extension | the same 14 names, as named exports |
| `./extensions` | object: Bots, CLIs, Crawlers, ExtraDevices, Emails, Fetchers, InApps, Libraries, MediaPlayers, Vehicles | the same 10 names |
| `./helpers` | object: getDeviceVendor, isAppleSilicon, isAIBot, isBot, isChromeFamily, isElectron, isFromEU, isFrozenUA, isStandalonePWA, getOutlookEdition | the same 10 names |
| `./bot-detection` | object: isAIAssistant, isAICrawler, isBot | the same |
| `./browser-detection` | object: isChromeFamily, isElectron, isFromEU, isStandalonePWA | the same |
| `./device-detection` | object: getDeviceVendor, isAppleSilicon | the same |

CommonJS main export:

- `require('ua-parser-js')` returns a function named `UAParser` with `length === 3`.
- Its own property names, in order, are `length, name, prototype, VERSION, BROWSER, CPU, DEVICE, OS, ENGINE, UAParser`.
- `UAParser.UAParser === UAParser`, so `const { UAParser } = require('ua-parser-js')` works.

ESM main export:

- The `UAParser` function exported by the ESM entry has the statics `VERSION, BROWSER, CPU, DEVICE, OS, ENGINE`.
- It has no `UAParser` self-reference.
- `import UAParser from 'ua-parser-js'` fails with `SyntaxError` (`does not provide an export named 'default'`).

Browser bundles in `dist/`:

- `ua-parser.min.js` and `ua-parser.pack.js` are classic scripts.
  - With a `window` and no module system, they define the global `window.UAParser`.
  - With `module.exports` present, they assign the function there.
  - With an AMD `define` that has `define.amd`, they call `define(factory)` and create no global.
- `ua-parser.min.mjs` and `ua-parser.pack.mjs` export `UAParser`. None of the four bundles includes extensions.
- On a 6,241-UA sample their parse output was identical to the main entry's.
- jQuery and Zepto integration happens when `window.jQuery` or `window.Zepto` exists at load time:
  - the bundle sets `$.ua` to the parse result of `navigator.userAgent`;
  - `$.ua` has the keys `ua, browser, cpu, device, engine, os, get, set`;
  - `$.ua.get()` returns the UA string;
  - `$.ua.set(str)` re-parses `str` and replaces the fields on `$.ua`.

uasift must ship the same subpaths, the same CJS and ESM shapes and the same bundle globals.

## 2. Statics

The values are exact. They are plain, non-frozen objects.

- `VERSION`: `"2.0.11"`.
- `BROWSER`: `{NAME:"name", VERSION:"version", MAJOR:"major", TYPE:"type"}`.
- `CPU`: `{ARCHITECTURE:"architecture"}`.
- `DEVICE`: `{MODEL:"model", VENDOR:"vendor", TYPE:"type", CONSOLE:"console", MOBILE:"mobile", SMARTTV:"smarttv", TABLET:"tablet", WEARABLE:"wearable", EMBEDDED:"embedded"}`.
  - The key order shown is the runtime order.
  - There is no `XR` key at runtime, although the `.d.ts` declares `XR: 'xr'`.
  - Do not add it. Adding it would change `Object.keys(UAParser.DEVICE)`.
- `ENGINE`: `{NAME:"name", VERSION:"version"}`.
- `OS`: `{NAME:"name", VERSION:"version"}`.
- `UAParser.ENGINE === UAParser.OS` is `true`: they are the same object.

## 3. Calling forms and how arguments are told apart

`UAParser(a1, a2, a3)` can be called as a function or with `new`.

- As a function, it returns an **IResult**, the same as `new UAParser(a1, a2, a3).getResult()`.
- With `new`, it returns an instance, described in section 5.

Below, "isExt(v)" is true in exactly two cases:

- `v` is a non-null, non-array object whose first own enumerable key is one of `browser`, `cpu`, `device`, `engine`, `os`;
- `v` is an array whose first element satisfies the object case above.

Anything else is not an extension. That includes `{}`, `[]`, an array whose first element is `null`,
and an object whose first key is `user-agent`.

Arguments are resolved in this order. The resolution was established with a 310-combination matrix.

| a1 | UA string | extensions | headers |
|---|---|---|---|
| a string | a1 | a2 if isExt(a2), else none | a3 only if isExt(a2), else none |
| isExt(a1) | none (taken from headers or navigator) | a1 | a2 if `typeof a2 === 'object'` (null included), else a3 |
| another object (`null`, `{}`, `[]`, a plain headers object, a `Headers` instance) | none | none | a1; a2 and a3 are ignored |
| `undefined`, number, boolean or function | none | a2 if isExt(a2), else none | a3 |

Consequences that uasift must reproduce:

- `UAParser('curl/1', {'user-agent': 'x', 'sec-ch-ua-platform': '"Linux"'})` ignores the object entirely, including for client hints.
- `UAParser(undefined, headers)` also ignores the headers.
- To pass headers together with a UA string, use the three-argument form with a valid extension in the middle.
- `UAParser(headers)` and `UAParser(undefined, undefined, headers)` both use the headers.

When no UA string was resolved, the UA comes from the first of these that applies:

1. `headers['user-agent']`, if headers were resolved and that header is present (lookup rules in section 7).
2. `window.navigator.userAgent`, if `window` and `window.navigator` exist. The global `navigator` alone is
   not consulted: Node 22's built-in `navigator` is ignored unless `window.navigator` exists.
3. The empty string.

An explicit empty string `''` stays `''`; it does not fall back. The UA string, from any source, is
normalised as follows:

- If it is a string, leading whitespace is removed and the result is cut to its first 500 UTF-16 code
  units. Leading whitespace is anything JavaScript `\s` matches.
  - Trailing whitespace is kept: `'x  '` stays `'x  '`.
  - Whitespace is removed before cutting, so `'  ' + 'a'.repeat(600)` gives 500 `a`s.
  - Characters after position 500 never take part in matching. With `'a'.repeat(499) + ' Chrome/1'`, the browser is `{}`.
- If a header supplied an array, it is first joined with `", "`. `['  a', 'b']` becomes `'a, b'`.
- If a header supplied a non-string, non-array value (a number or an object), that value is used
  unchanged as `ua`. Nothing matches it, and `result.ua` is that value: `{ua: 5, browser: {}, ...}`.

## 4. The result objects (IData)

`IResult` has six own enumerable data properties, in this order: `ua, browser, cpu, device, engine, os`.

Each component is an object whose own enumerable keys are present even when undefined, in this order:

| Component | Keys (order) |
|---|---|
| browser | `name, version, major, type` |
| cpu | `architecture` |
| device | `type, model, vendor` (type comes first; see the note below) |
| engine | `name, version` |
| os | `name, version` |

Notes on the component objects:

- Because undefined-valued keys are own properties, `Object.keys(r.browser)` is always the four browser
  keys, and `'type' in r.browser` is `true`.
- `JSON.stringify` drops undefined values, so an empty component serialises as `{}`.
- Device key order: when a rule sets `vendor` before `model`, both are already present, so the
  serialisation order stays `type, model, vendor`. For example: `{"type":"mobile","model":"SM-G991B","vendor":"Samsung"}`.
- All data properties are ordinary writable, enumerable and configurable properties.

The constructor is named `IData`. Prototype methods are **enumerable**, so `for...in` lists them after
the data keys:

| Object | `for...in` order |
|---|---|
| IResult | `ua, browser, cpu, device, engine, os, getItem, withClientHints, withFeatureCheck, then` |
| component | e.g. `name, version, major, type, getItem, withClientHints, withFeatureCheck, is, toString, then` |

The prototype structure:

- IResult's prototype holds `constructor, getItem, withClientHints, withFeatureCheck, then`. Its own prototype is `Object.prototype`.
- A component's prototype holds `is, toString, withClientHints, withFeatureCheck`. `getItem` and `then` are inherited from one level further up.

IResult has no `is` and no custom `toString`: `String(result)` is `"[object Object]"`.

### 4.1 `toString()` (components)

- The defined values are joined with a single space, in this fixed order per component:
  - browser: name, version (major and type are left out);
  - engine: name, version;
  - os: name, version;
  - device: vendor, model (type is left out);
  - cpu: architecture.
- If nothing is defined, the result is the string `"undefined"`.
- Examples: `"Chrome 120.0.0.0"`, `"Windows 10"`, `"Samsung SM-G991B"`, `"amd64"`, `"Blink 120.0.0.0"`.

### 4.2 `is(value)` (components)

The author worked this rule out from about 120 recorded calls. It reproduces all of them.

1. **Compared fields.** Only these fields take part:
   - browser: `name` and `type` (never `version` or `major`);
   - engine: `name`;
   - os: `name`;
   - device: `type`, `model` and `vendor`;
   - cpu: `architecture`.
2. **String argument.** Normalise both the argument and each compared field value the same way:
   1. Lower-case the string.
   2. For the browser component only, remove one trailing `"browser"` and the single space before it if
      there is one.
   3. For the os component only, remove one trailing `"os"` and the single space before it if there is
      one.

   `is` is true if the normalised argument equals any normalised field value. An undefined field never
   equals a string.
3. **`undefined` or `null` argument.** `is` is true if any compared field is undefined.
4. **Any other argument** (number, object or array). `is` is false.

| Component value | Call | Result |
|---|---|---|
| browser `Chrome` | `is('chrome')`, `is('Chrome')`, `is('chrome browser')`, `is('chromebrowser')`, `is('CHROMEBROWSER')` | true |
| browser `Chrome` | `is('Chrome  Browser')` (two spaces), `is('chrome-browser')`, `is('chrome browser ')`, `is('browser')`, `is('120')` | false |
| browser `Android Browser` | `is('android')`, `is('androidbrowser')` | true |
| browser `Android Browser` | `is('android browserbrowser')` | false |
| browser `UCBrowser` | `is('uc')`, `is('uc browser')` | true |
| browser `Mobile Chrome` | `is('mobile')`, `is('chrome')` | false |
| browser Facebook, type `inapp` | `is('inapp')`, `is('facebook')` | true |
| browser Facebook, type `inapp` | `is('440')`, `is('Facebook 440.0.0.0')` | false |
| os `Windows` | `is('windows os')`, `is('windowsos')`, `is('windows OS')` | true |
| os `Windows` | `is('windows  os')`, `is('windows\tos')`, `is('windows browser')`, `is('10')`, `is('Windows 10')` | false |
| os `Chrome OS` | `is('chrome')`, `is('chromeos')` | true |
| os `macOS` | `is('mac')`, `is('mac os')` | true |
| os `macOS` | `is('macosos')` | false |
| os `KAIOS` | `is('kai')` | true |
| os `KAIOS` | `is('kaios os')` | false |
| engine `Blink` | `is('blink')` | true |
| engine `Blink` | `is('blink engine')` | false |
| device Samsung SM-G991B mobile | `is('mobile')`, `is('samsung')`, `is('sm-g991b')` | true |
| device Samsung SM-G991B mobile | `is('Samsung SM-G991B')` | false |
| cpu `amd64` | `is('AMD64')` | true |
| browser Chrome (type undefined) | `is(undefined)`, `is(null)` | true |
| browser Facebook (all four fields set) | `is(undefined)` | false |
| any empty component | `is()` | true |
| any component | `is(5)`, `is({})`, `is([])` | false |

### 4.3 `then(cb)`

- `then` is synchronous. It builds a shallow copy of the object that has the same prototype methods.
  The sub-objects are shared: `copy.browser === result.browser`.
- It calls `cb(copy)` and returns `copy`. `cb`'s return value is ignored.
- If `cb` is missing or not a function, it throws `TypeError: cb is not a function`.
- Because IResult is a thenable, `await result` resolves to such a copy, not to `result` itself.

### 4.4 `getItem()`

- `getItem` is undeclared in the `.d.ts` and undocumented. It returns an internal record whose
  top-level keys are `itemType, ua, uaCH, rgxMap, data`.
- uasift must provide a `getItem` function on the prototype so that `for...in` and duck-typing match.
- The content of the record is **not specified**, and uasift may return any object with those keys.

### 4.5 `withClientHints()` and `withFeatureCheck()`

- Both exist on IResult and on every component. Details are in 08-client-hints.md.
- In Node, which has no `window.navigator.userAgentData`, both are synchronous. Each mutates the object
  it is called on and returns that same object (`r.withClientHints() === r`).
- In a browser that has `navigator.userAgentData`, `withClientHints()` returns a Promise.
- `withFeatureCheck()` is always synchronous and returns the same object.

## 5. The instance (`new UAParser(...)`)

Methods:

- The instance's own enumerable properties are nine methods, in this order:
  `getBrowser, getCPU, getDevice, getEngine, getOS, getResult, getUA, setUA, useExtension`.
- Each instance has its own copies, so `a.getBrowser !== b.getBrowser`.
- The instance prototype holds only `constructor`. `instance instanceof UAParser` is `true`.

Serialisation:

- `JSON.stringify(instance)` is `"{}"`, because functions are dropped.
- `String(instance)` is `"[object Object]"`.

Behaviour:

- `getResult()` returns a fresh IResult on every call. `getBrowser()` etc. return fresh component objects.
- `getUA()` returns the normalised UA (section 3). In Node with no headers, it returns `""`.
- `setUA(x)`:
  - if `x` is a string, it applies the normalisation in section 3 and stores the result;
  - otherwise it keeps the previous UA unchanged;
  - it returns `this`.
- `useExtension(ext)`:
  - merges `ext` into the instance's regex maps. Merging is cumulative: an earlier `useExtension` or
    constructor extension stays active;
  - the newest extension is checked first (02-extensions.md §3);
  - it returns `this`;
  - `useExtension(undefined)` and `useExtension('x')` are no-ops.
- A result obtained before `setUA` keeps its old `ua`: results are snapshots.

## 6. Extensions argument errors

The exact messages, with `name` `TypeError`:

| Input | Message |
|---|---|
| a regex slot that is not a RegExp, e.g. `{browser: [['notregex'], ['name']]}` | `regex[(j++)].exec is not a function` |
| an array of extensions where a later element's key value is not an array, e.g. `[E, {browser: 5}]`, or the element is itself an array (`[E, [E]]`) | `extensions[i][j].concat is not a function` |
| an array of extensions where a later element's key value is null (`[E, {browser: null}]`) | `Cannot read properties of null (reading 'concat')` |

Errors are thrown at parse time, by `getResult`/`getBrowser`/the function call, not at construction.
Section 2 of 02-extensions.md lists the inputs that are silently ignored.

## 7. Headers

- Accepted forms are a plain object (`Record<string, string | string[] | undefined>`) and a WHATWG
  `Headers` instance. A `Map` is not supported: it is treated as a headers object with no entries.
- Header names are matched case-insensitively. When a plain object holds the same name in several
  cases, the **last** one in property order wins: `{'user-agent':'a','User-Agent':'b'}` gives `'b'`.
- For a `Headers` instance, the platform has already combined duplicates: `"a, b"`.
- An array value is joined with `", "`.
- `undefined`, `null` and `[]` count as absent, which gives `ua === ""` in Node.
- Header values are also used by `withClientHints()` (08).

## 8. Undefined, empty and odd UAs

| Call | `ua` | Fields |
|---|---|---|
| `UAParser()` in Node | `""` | all empty |
| `UAParser(null)`, `UAParser(123)`, `UAParser(true)`, `UAParser([])`, `UAParser(() => 1)` | `""` | all empty |
| `UAParser('')` | `""` | all empty |
| a 700-character string | first 500 characters | as for the cut string |
| `new UAParser('  x').getUA()` | `"x"` | |

## 9. The enums (`./enums`)

- Six aliases are the identical objects:
  - `Browser === BrowserName`
  - `CPU === CPUArch`
  - `Device === DeviceType`
  - `Vendor === DeviceVendor`
  - `Engine === EngineName`
  - `OS === OSName`
- Every exported enum object is frozen, including the nested `Extension` objects.
- The authoritative, exact content is `golden/enums.json`, a JSON dump of the CJS export. uasift's
  enums must equal it deep-equally, with the same key order.
- The appendix below repeats it in readable form.

Compared with alpha.3 (MIT), where the enums module exported `BrowserName, CPUArch, DeviceType,
DeviceVendor, EngineName, OSName`:

- New exports: `Browser, CPU, Device, Vendor, Engine, OS` (the aliases), `BrowserType` and `Extension`.
- `BrowserName`: 164 keys added; `MOBILE_CHROME`, `MOBILE_SAFARI`, `MOBILE_FIREFOX` and `ANDROID_BROWSER` removed.
  - The same values now sit under `CHROME_MOBILE`, `SAFARI_MOBILE`, `FIREFOX_MOBILE` and `ANDROID`.
- `CPUArch`: 11 keys added; `IA32, AMD64, ARM64, ARMHF, _68K, IRIX64, MIPS64, SPARC64` removed.
  - Their replacements are `X86, X86_64, ARM_64, ARM_HF, 68K, IRIX_64, MIPS_64, SPARC_64`.
- `DeviceType`: `XR` and `DESKTOP` added.
- `DeviceVendor`: 73 keys added. `EngineName`: 4 added. `OSName`: 89 added. No value changed.

Some enum values never appear in a 2.0.11 parse result. For example, `DeviceType.DESKTOP` is
`"desktop"`, yet no rule produces it. The enums are data and are not a list of possible outputs.

## Not determined

- The internal content of `getItem()`. This is deliberately unspecified.

## Appendix: enum listing

This appendix was generated from the CJS export of 2.0.11. It lists every pair as `KEY = "value"` in runtime key order. golden/enums.json holds the same data and is the authority.

### BrowserName (169 keys)

`115` = "115", `360` = "360", `2345` = "2345", `ALIPAY` = "Alipay", `ALOHA` = "Aloha", `AMAYA` = "Amaya", `ANDROID` = "Android Browser", `ARORA` = "Arora", `ATLAS` = "Atlas", `AVANT` = "Avant", `AVAST` = "Avast Secure Browser", `AVG` = "AVG Secure Browser", `AVIRA` = "Avira Secure Browser", `BAIDU` = "Baidu", `BASILISK` = "Basilisk", `BERTINA` = "Bertina", `BING` = "Bing", `BLAZER` = "Blazer", `BOLT` = "Bolt", `BOWSER` = "Bowser", `BRAVE` = "Brave", `CAMINO` = "Camino", `CHATGPT` = "ChatGPT", `CHIMERA` = "Chimera", `CHROME` = "Chrome", `CHROME_HEADLESS` = "Chrome Headless", `CHROME_MOBILE` = "Mobile Chrome", `CHROME_WEBVIEW` = "Chrome WebView", `CHROMIUM` = "Chromium", `COBALT` = "Cobalt", `COC_COC` = "Coc Coc", `CONKEROR` = "Conkeror", `DAUM` = "Daum", `DILLO` = "Dillo", `DOLPHIN` = "Dolphin", `DOOBLE` = "Dooble", `DORIS` = "Doris", `DRAGON` = "Dragon", `DUCKDUCKGO` = "DuckDuckGo", `ECOSIA` = "Ecosia", `EDGE` = "Edge", `EDGE_WEBVIEW` = "Edge WebView", `EDGE_WEBVIEW2` = "Edge WebView2", `ELECTRON` = "Electron", `EPIPHANY` = "Epiphany", `FACEBOOK` = "Facebook", `FALKON` = "Falkon", `FIREBIRD` = "Firebird", `FIREFOX` = "Firefox", `FIREFOX_FOCUS` = "Firefox Focus", `FIREFOX_MOBILE` = "Mobile Firefox", `FIREFOX_REALITY` = "Firefox Reality", `FENNEC` = "Fennec", `FLOCK` = "Flock", `FLOW` = "Flow", `GO` = "GoBrowser", `GOOGLE_SEARCH` = "GSA", `HELIO` = "Helio", `HEYTAP` = "HeyTap", `HIBROWSER` = "HiBrowser", `HUAWEI` = "Huawei Browser", `ICAB` = "iCab", `ICE` = "ICE Browser", `ICEAPE` = "IceApe", `ICECAT` = "IceCat", `ICEDRAGON` = "IceDragon", `ICEWEASEL` = "IceWeasel", `IE` = "IE", `IE_MOBILE` = "IEMobile", `INSTAGRAM` = "Instagram", `IRIDIUM` = "Iridium", `IRON` = "Iron", `JASMINE` = "Jasmine", `KONQUEROR` = "Konqueror", `KAKAO` = "KakaoTalk", `KAKAO_STORY` = "KAKAOSTORY", `KHTML` = "KHTML", `K_MELEON` = "K-Meleon", `KLAR` = "Klar", `KLARNA` = "Klarna", `KINDLE` = "Kindle", `LENOVO` = "Smart Lenovo Browser", `LADYBIRD` = "Ladybird", `LG` = "LG Browser", `LIBREWOLF` = "LibreWolf", `LIEBAO` = "LBBROWSER", `LIGHTHOUSE` = "Lighthouse", `LIGHTPANDA` = "Lightpanda", `LINE` = "Line", `LINKEDIN` = "LinkedIn", `LINKS` = "Links", `LUAKIT` = "Luakit", `LUNASCAPE` = "Lunascape", `LYNX` = "Lynx", `MAEMO` = "Maemo Browser", `MAXTHON` = "Maxthon", `MIDORI` = "Midori", `MINIMO` = "Minimo", `MIUI` = "MIUI Browser", `MOZILLA` = "Mozilla", `MOSAIC` = "Mosaic", `NAVER` = "Naver", `NETFRONT` = "NetFront", `NETSCAPE` = "Netscape", `NETSURF` = "Netsurf", `NOKIA` = "Nokia Browser", `NORTON` = "Norton Private Browser", `OBIGO` = "Obigo", `OCULUS` = "Oculus Browser", `OMNIWEB` = "OmniWeb", `OPERA` = "Opera", `OPERA_COAST` = "Opera Coast", `OPERA_GX` = "Opera GX", `OPERA_MINI` = "Opera Mini", `OPERA_MOBI` = "Opera Mobi", `OPERA_NEON` = "Opera Neon", `OPERA_TABLET` = "Opera Tablet", `OPERA_TOUCH` = "Opera Touch", `OTTER` = "Otter", `OVI` = "OviBrowser", `PALEMOON` = "PaleMoon", `PHANTOMJS` = "PhantomJS", `PHOENIX` = "Phoenix", `PICOBROWSER` = "Pico Browser", `POLARIS` = "Polaris", `PUFFIN` = "Puffin", `QQ` = "QQBrowser", `QQ_LITE` = "QQBrowserLite", `QUARK` = "Quark", `QUPZILLA` = "QupZilla", `QUTEBROWSER` = "qutebrowser", `QWANT` = "Qwant", `REKONQ` = "rekonq", `ROCKMELT` = "Rockmelt", `SAFARI` = "Safari", `SAFARI_MOBILE` = "Mobile Safari", `SAILFISH` = "Sailfish Browser", `SAMSUNG` = "Samsung Internet", `SEAMONKEY` = "SeaMonkey", `SILK` = "Silk", `SKYFIRE` = "Skyfire", `SLEIPNIR` = "Sleipnir", `SLIMBOAT` = "SlimBoat", `SLIMBROWSER` = "SlimBrowser", `SLIMJET` = "Slimjet", `SNAPCHAT` = "Snapchat", `SOGOU_EXPLORER` = "Sogou Explorer", `SOGOU_MOBILE` = "Sogou Mobile", `STEAM` = "Steam", `SURF` = "Surf", `SWIFTFOX` = "Swiftfox", `TESLA` = "Tesla", `TIKTOK` = "TikTok", `TIZEN` = "Tizen Browser", `TWITTER` = "Twitter", `UC` = "UCBrowser", `UP` = "UP.Browser", `VIVALDI` = "Vivaldi", `VIVO` = "Vivo Browser", `W3M` = "w3m", `WATERFOX` = "Waterfox", `WEBKIT` = "WebKit", `WECHAT` = "WeChat", `WEIBO` = "Weibo", `WHALE` = "Whale", `WHATSAPP` = "WhatsApp", `WOLVIC` = "Wolvic", `YANDEX` = "Yandex", `ZALO` = "Zalo"

### BrowserType (7 keys)

`CRAWLER` = "crawler", `CLI` = "cli", `EMAIL` = "email", `FETCHER` = "fetcher", `INAPP` = "inapp", `MEDIAPLAYER` = "mediaplayer", `LIBRARY` = "library"

### CPUArch (18 keys)

`68K` = "68k", `ALPHA` = "alpha", `ARM` = "arm", `ARM_64` = "arm64", `ARM_HF` = "armhf", `AVR` = "avr", `AVR_32` = "avr32", `IA64` = "ia64", `IRIX` = "irix", `IRIX_64` = "irix64", `MIPS` = "mips", `MIPS_64` = "mips64", `PA_RISC` = "pa-risc", `PPC` = "ppc", `SPARC` = "sparc", `SPARC_64` = "sparc64", `X86` = "ia32", `X86_64` = "amd64"

### DeviceType (8 keys)

`CONSOLE` = "console", `EMBEDDED` = "embedded", `MOBILE` = "mobile", `SMARTTV` = "smarttv", `TABLET` = "tablet", `WEARABLE` = "wearable", `XR` = "xr", `DESKTOP` = "desktop"

### DeviceVendor (82 keys)

`ACER` = "Acer", `ADVAN` = "Advan", `ALCATEL` = "Alcatel", `AMAZON` = "Amazon", `ANBERNIC` = "Anbernic", `APPLE` = "Apple", `ARCHOS` = "Archos", `ASUS` = "ASUS", `ATT` = "AT&T", `BENQ` = "BenQ", `BLACKBERRY` = "BlackBerry", `BLACKVIEW` = "Blackview", `BLU` = "BLU", `CAT` = "Cat", `COOLPAD` = "Coolpad", `CUBOT` = "CUBOT", `DELL` = "Dell", `ENERGIZER` = "Energizer", `ESSENTIAL` = "Essential", `FACEBOOK` = "Facebook", `FAIRPHONE` = "Fairphone", `GEEKSPHONE` = "GeeksPhone", `GENERIC` = "Generic", `GOOGLE` = "Google", `HISENSE` = "Hisense", `HMD` = "HMD", `HONOR` = "Honor", `HP` = "HP", `HTC` = "HTC", `HUAWEI` = "Huawei", `IMO` = "IMO", `INFINIX` = "Infinix", `ITEL` = "itel", `JOLLA` = "Jolla", `KOBO` = "Kobo", `LAVA` = "Lava", `LENOVO` = "Lenovo", `LG` = "LG", `LOGITECH` = "Logitech", `MEIZU` = "Meizu", `MICROMAX` = "Micromax", `MICROSOFT` = "Microsoft", `MOTOROLA` = "Motorola", `NEXIAN` = "Nexian", `NINTENDO` = "Nintendo", `NOKIA` = "Nokia", `NOTHING` = "Nothing", `NVIDIA` = "Nvidia", `ONEPLUS` = "OnePlus", `OPPO` = "OPPO", `OUYA` = "Ouya", `PALM` = "Palm", `PANASONIC` = "Panasonic", `PEBBLE` = "Pebble", `PHILIPS` = "Philips", `PICO` = "Pico", `POLYTRON` = "Polytron", `REALME` = "Realme", `RETROID` = "Retroid", `RIM` = "RIM", `ROKU` = "Roku", `SAMSUNG` = "Samsung", `SHARP` = "Sharp", `SIEMENS` = "Siemens", `SMARTFREN` = "Smartfren", `SONY` = "Sony", `SPRINT` = "Sprint", `TCL` = "TCL", `TECHNISAT` = "TechniSAT", `TECNO` = "TECNO", `TESLA` = "Tesla", `T_MOBILE` = "T-Mobile", `ULEFONE` = "Ulefone", `VALVE` = "Valve", `VIVO` = "Vivo", `VIZIO` = "Vizio", `VODAFONE` = "Vodafone", `WIKO` = "Wiko", `XBOX` = "Xbox", `XIAOMI` = "Xiaomi", `ZEBRA` = "Zebra", `ZTE` = "ZTE"

### EngineName (22 keys)

`AMAYA` = "Amaya", `ARKWEB` = "ArkWeb", `BLINK` = "Blink", `DILLO` = "Dillo", `EDGEHTML` = "EdgeHTML", `FLOW` = "Flow", `GECKO` = "Gecko", `GOANNA` = "Goanna", `ICAB` = "iCab", `KHTML` = "KHTML", `LIBWEB` = "LibWeb", `LIGHTPANDA` = "Lightpanda", `LINKS` = "Links", `LYNX` = "Lynx", `NETFRONT` = "NetFront", `NETSURF` = "NetSurf", `PRESTO` = "Presto", `SERVO` = "Servo", `TASMAN` = "Tasman", `TRIDENT` = "Trident", `W3M` = "w3m", `WEBKIT` = "WebKit"

### OSName (94 keys)

`AIX` = "AIX", `AMIGA_OS` = "Amiga OS", `ANDROID` = "Android", `ANDROID_X86` = "Android-x86", `ARCAOS` = "ArcaOS", `ARCH` = "Arch", `BADA` = "Bada", `BEOS` = "BeOS", `BLACKBERRY` = "BlackBerry", `CENTOS` = "CentOS", `CHROME_OS` = "Chrome OS", `CHROMECAST` = "Chromecast", `CHROMECAST_ANDROID` = "Chromecast Android", `CHROMECAST_FUCHSIA` = "Chromecast Fuchsia", `CHROMECAST_LINUX` = "Chromecast Linux", `CHROMECAST_SMARTSPEAKER` = "Chromecast SmartSpeaker", `CONTIKI` = "Contiki", `DEBIAN` = "Debian", `DEEPIN` = "Deepin", `DRAGONFLY` = "DragonFly", `ELEMENTARY_OS` = "elementary OS", `FEDORA` = "Fedora", `FIREFOX_OS` = "Firefox OS", `FREEBSD` = "FreeBSD", `FUCHSIA` = "Fuchsia", `GENTOO` = "Gentoo", `GHOSTBSD` = "GhostBSD", `GNU` = "GNU", `HAIKU` = "Haiku", `HARMONYOS` = "HarmonyOS", `HP_UX` = "HP-UX", `HURD` = "Hurd", `IOS` = "iOS", `JOLI` = "Joli", `KAIOS` = "KaiOS", `KNOPPIX` = "Knoppix", `KUBUNTU` = "Kubuntu", `LINPUS` = "Linpus", `LINSPIRE` = "Linspire", `LINUX` = "Linux", `MACOS` = "macOS", `MAEMO` = "Maemo", `MAGEIA` = "Mageia", `MANDRIVA` = "Mandriva", `MANJARO` = "Manjaro", `MEEGO` = "MeeGo", `MINIX` = "Minix", `MINT` = "Mint", `MORPH_OS` = "Morph OS", `NETBSD` = "NetBSD", `NETRANGE` = "NetRange", `NETTV` = "NetTV", `NINTENDO` = "Nintendo", `OPENHARMONY` = "OpenHarmony", `OPENBSD` = "OpenBSD", `OPENVMS` = "OpenVMS", `OS2` = "OS/2", `PALM` = "Palm", `PC_BSD` = "PC-BSD", `PCLINUXOS` = "PCLinuxOS", `PICO` = "Pico", `PLAN9` = "Plan9", `PLAYSTATION` = "PlayStation", `QNX` = "QNX", `RASPBIAN` = "Raspbian", `REDHAT` = "RedHat", `RIM_TABLET_OS` = "RIM Tablet OS", `RISC_OS` = "RISC OS", `SABAYON` = "Sabayon", `SAILFISH` = "Sailfish", `SERENITYOS` = "SerenityOS", `SERIES40` = "Series40", `SLACKWARE` = "Slackware", `SOLARIS` = "Solaris", `STEAMOS` = "SteamOS", `SUSE` = "SUSE", `SYMBIAN` = "Symbian", `TIZEN` = "Tizen", `UBUNTU` = "Ubuntu", `UBUNTU_TOUCH` = "Ubuntu Touch", `UNIX` = "Unix", `VECTORLINUX` = "VectorLinux", `VEGA_OS` = "Vega OS", `WATCHOS` = "watchOS", `WEBOS` = "WebOS", `WINDOWS` = "Windows", `WINDOWS_CE` = "Windows CE", `WINDOWS_IOT` = "Windows IoT", `WINDOWS_MOBILE` = "Windows Mobile", `WINDOWS_PHONE` = "Windows Phone", `WINDOWS_RT` = "Windows RT", `XBOX` = "Xbox", `XUBUNTU` = "Xubuntu", `ZENWALK` = "Zenwalk"

### Extension.BrowserName.CLI (6 keys)

`CURL` = "curl", `ELINKS` = "ELinks", `HTTPIE` = "HTTPie", `LYNX` = "Lynx", `POWERSHELL` = "PowerShell", `WGET` = "Wget"

### Extension.BrowserName.Crawler (181 keys)

`AHREFS_BOT` = "AhrefsBot", `AI2_BOT` = "AI2Bot", `AIHIT_BOT` = "aiHitBot", `ALGOLIA_CRAWLER` = "Algolia Crawler", `APPLE_BOT` = "Applebot", `APPLE_BOT_EXTENDED` = "Applebot-Extended", `ASK_TEOMA` = "Teoma", `AMAZON_BOT` = "Amazonbot", `AMAZON_CONTXBOT` = "contxbot", `AMAZON_SEARCHBOT` = "Amzn-SearchBot", `ANTHROPIC_AI` = "anthropic-ai", `ANTHROPIC_CLAUDE_BOT` = "ClaudeBot", `ANTHROPIC_CLAUDE_SEARCHBOT` = "Claude-SearchBot", `ANTHROPIC_CLAUDE_WEB` = "Claude-Web", `ARCHIVEORG_BOT` = "archive.org_bot", `ATLASSIAN_BOT` = "atlassian-bot", `AUDISTO_CRAWLER` = "Audisto Crawler", `AWARIO_BOT` = "AwarioBot", `AWARIO_SMARTBOT` = "AwarioSmartBot", `AWARIO_RSSBOT` = "AwarioRssBot", `BAIDU_ADS` = "Baidu-ADS", `BAIDU_SPIDER` = "Baiduspider", `BAIDU_SPIDER_ADS` = "Baiduspider-ads", `BAIDU_SPIDER_CPRO` = "Baiduspider-cpro", `BAIDU_SPIDER_FAVO` = "Baiduspider-favo", `BAIDU_SPIDER_IMAGE` = "Baiduspider-image", `BAIDU_SPIDER_NEWS` = "Baiduspider-news", `BAIDU_SPIDER_RENDER` = "Baiduspider-render", `BAIDU_SPIDER_VIDEO` = "Baiduspider-video", `BLEX_BOT` = "BLEXBot", `BORDERX_BOT` = "BorderxBot", `BOTIFY` = "botify", `BRAVE_BOT` = "Bravebot", `BRIGHTEDGE_CRAWLER` = "BrightEdge Crawler", `BYTEDANCE_BYTESPIDER` = "Bytespider", `BYTEDANCE_TIKTOKSPIDER` = "TikTokSpider", `CLOUDFLARE_AUTORAG` = "Cloudflare-AutoRAG", `CLOUDFLARE_CRAWLER` = "CloudflareBrowserRenderingCrawler", `COMMON_CRAWL_CCBOT` = "CCBot", `COCCOC_BOT_WEB` = "coccocbot-web", `COCCOC_BOT_IMAGE` = "coccocbot-image", `COHERE_TRAINING_DATA_CRAWLER` = "cohere-training-data-crawler", `COMSCORE_PROXIMIC` = "proximic", `COTOYOGI` = "Cotoyogi", `COVEO_BOT` = "Coveobot", `CRITEO_BOT` = "CriteoBot", `DATAFORSEO_BOT` = "DataForSeoBot", `DAUM` = "Daum", `DAUM_DAUMOA` = "Daumoa", `DAUM_DAUMOA_IMAGE` = "Daumoa-image", `DEEPSEEK_BOT` = "DeepSeekBot", `DIFFBOT` = "Diffbot", `DUCKDUCKGO_BOT` = "DuckDuckBot", `DUCKDUCKGO_FAVICONS_BOT` = "DuckDuckGo-Favicons-Bot", `ELASTIC` = "Elastic", `ELASTIC_SWIFTYPE_BOT` = "Swiftbot", `EXALEAD_EXABOT` = "Exabot", `FIRECRAWL_AGENT` = "FirecrawlAgent", `FISH_BOT` = "FishBot", `FREESPOKE` = "Freespoke", `GOOGLE_ADSBOT` = "AdsBot-Google", `GOOGLE_ADSBOT_MOBILE` = "Adsbot-Google-Mobile", `GOOGLE_ADSENSE` = "AdSense", `GOOGLE_APIS` = "APIs-Google", `GOOGLE_BOT` = "Googlebot", `GOOGLE_BOT_IMAGE` = "Googlebot-Image", `GOOGLE_BOT_NEWS` = "Googlebot-News", `GOOGLE_BOT_VIDEO` = "Googlebot-Video", `GOOGLE_CLOUDVERTEXBOT` = "Google-CloudVertexBot", `GOOGLE_EXTENDED` = "Google-Extended", `GOOGLE_INSPECTIONTOOL` = "Google-InspectionTool", `GOOGLE_MEDIAPARTNERS` = "Mediapartners-Google", `GOOGLE_NOTEBOOKLM` = "Google-NotebookLM", `GOOGLE_OTHER` = "GoogleOther", `GOOGLE_OTHER_IMAGE` = "GoogleOther-Image", `GOOGLE_OTHER_VIDEO` = "GoogleOther-Video", `GOOGLE_SAFETY` = "Google-Safety", `GOOGLE_STOREBOT` = "Storebot-Google", `HEADLINE` = "Headline", `HIVE_IMAGESIFTBOT` = "ImagesiftBot", `HUAWEI_PANGUBOT` = "PanguBot", `HUAWEI_PETALBOT` = "PetalBot", `HUBSPOT_CRAWLER` = "HubSpot Crawler", `HUGGINGFACE_BOT` = "HuggingFace-Bot", `HUNTER_VELENPUBLICWEBCRAWLER` = "VelenPublicWebCrawler", `IA_ARCHIVER` = "ia_archiver", `IASK_BOT` = "iAskBot", `KAGI_BOT` = "Kagibot", `KANGAROO_BOT` = "Kangaroo Bot", `LINE_SPIDER` = "Linespider", `LINER_BOT` = "LinerBot", `LINKEDIN_BOT` = "LinkedInBot", `MAGPIE_CRAWLER` = "magpie-crawler", `MARGINALIA` = "marginalia", `META_EXTERNALADS` = "meta-externalads", `META_EXTERNALAGENT` = "meta-externalagent", `META_FACEBOOKBOT` = "FacebookBot", `META_FACEBOOKCATALOG` = "facebookcatalog", `META_FACEBOOKEXTERNALHIT` = "facebookexternalhit", `META_WEBINDEXER` = "meta-webindexer", `MAJESTIC_MJ12BOT` = "MJ12bot", `MICROSOFT_BINGBOT` = "Bingbot", `MICROSOFT_MSNBOT` = "msnbot", `MICROSOFT_ADIDXBOT` = "adidxbot", `MOJEEK_BOT` = "MojeekBot", `MOONSHOT_KIMIBOT` = "KimiBot", `MOONSHOT_KIMI_SEARCHBOT` = "Kimi-SearchBot", `MOZ_DOTBOT` = "DotBot", `ONCRAWL` = "OnCrawl", `ONESPOT_SCRAPERBOT` = "Onespot-ScraperBot", `OPENAI_GPTBOT` = "GPTBot", `OPENAI_SEARCH_BOT` = "OAI-SearchBot", `PERPLEXITY_BOT` = "PerplexityBot", `QIHOO_360_SPIDER` = "360Spider", `QUALIFIED_BOT` = "QualifiedBot", `QWANT_BOT` = "Qwantbot", `QWANT_BOT_NEWS` = "Qwantbot-news", `REPLICATE_BOT` = "Replicate-Bot", `RUNPOD_BOT` = "RunPod-Bot", `SB_INTUITIONS_BOT` = "SBIntuitionsBot", `SEEKPORT_BOT` = "SeekportBot", `SEMRUSH_BOT` = "SemrushBot", `SEMRUSH_BOT_BACKLINK` = "SemrushBot-BA", `SEMRUSH_BOT_CONTENTSHAKE` = "SemrushBot-OCOB", `SEMRUSH_BOT_SEO_CHECKER` = "SemrushBot-SI", `SEMRUSH_BOT_SWA` = "SemrushBot-SWA", `SEZNAM_BOT` = "SeznamBot", `SITEIMPROVE` = "Siteimprove", `SOGOU_PIC_SPIDER` = "Sogou Pic Spider", `SOGOU_WEB_SPIDER` = "Sogou web spider", `STARTPAGE` = "Startpage", `STARTPAGE_PRIVATEIMAGEPROXY` = "StartpagePrivateImageProxy", `SURLY_BOT` = "SurdotlyBot", `TIMPI_BOT` = "Timpibot", `TOGETHER_BOT` = "Together-Bot", `TURNITIN_BOT` = "TurnitinBot", `TWIN_AGENT` = "TwinAgent", `VERCEL_V0BOT` = "v0bot", `WEBZIO` = "webzio", `WEBZIO_EXTENDED` = "Webzio-Extended", `WEBZIO_OMGILI` = "omgili", `WEBZIO_OMGILI_BOT` = "omgilibot", `XAI_BOT` = "xAI-Bot", `YACY_BOT` = "yacybot", `YAHOO_JAPAN` = "Y!J-BRW", `YAHOO_SLURP` = "Yahoo! Slurp", `YANDEX_ACCESSIBILITY_BOT` = "YandexAccessibilityBot", `YANDEX_ADDITIONAL_BOT` = "YandexAdditionalBot", `YANDEX_ADNET` = "YandexAdNet", `YANDEX_BLOGS` = "YandexBlogs", `YANDEX_BOT` = "YandexBot", `YANDEX_BOT_MIRRORDETECTOR` = "YandexBot MirrorDetector", `YANDEX_COMBOT` = "YandexComBot", `YANDEX_FAVICONS` = "YandexFavicons", `YANDEX_IMAGE_RESIZER` = "YandexImageResizer", `YANDEX_IMAGES` = "YandexImages", `YANDEX_MARKET` = "YandexMarket", `YANDEX_MEDIA` = "YandexMedia", `YANDEX_METRIKA` = "YandexMetrika", `YANDEX_MOBILE_BOT` = "YandexMobileBot", `YANDEX_MOBILE_SCREENSHOT_BOT` = "YandexMobileScreenShotBot", `YANDEX_NEWS` = "YandexNews", `YANDEX_ONTODB` = "YandexOntoDB", `YANDEX_ONTODB_API` = "YandexOntoDBAPI", `YANDEX_PARTNER` = "YandexPartner", `YANDEX_RCA` = "YandexRCA", `YANDEX_RENDERRESOURCES_BOT` = "YandexRenderResourcesBot", `YANDEX_SCREENSHOT_BOT` = "YandexScreenshotBot", `YANDEX_SPRAV_BOT` = "YandexSpravBot", `YANDEX_TRACKER` = "YandexTracker", `YANDEX_VERTICALS` = "YandexVerticals", `YANDEX_VERTIS` = "YandexVertis", `YANDEX_VIDEO` = "YandexVideo", `YANDEX_VIDEO_PARSER` = "YandexVideoParser", `YANDEX_WEBMASTER` = "YandexWebmaster", `YEP_BOT` = "YepBot", `YETI` = "Yeti", `YISOU_SPIDER` = "YisouSpider", `YOU_BOT` = "YouBot", `ZHIPU_CHATGLM_SPIDER` = "ChatGLM-Spider", `ZUM_BOT` = "ZumBot"

### Extension.BrowserName.Email (63 keys)

`AIRMAIL` = "Airmail", `ALPINE` = "Alpine", `ANDROID_MAIL` = "Android", `APPLE_MAIL` = "Mail", `AQUA_MAIL` = "AquaMail", `BALSA` = "Balsa", `BARCA` = "Barca", `BLUEMAIL` = "BlueMail", `CANARY` = "Canary", `CLAWS_MAIL` = "Claws Mail", `DAUM_MAIL` = "DaumMail", `EM_CLIENT` = "eM Client", `EUDORA` = "Eudora", `EVOLUTION` = "Evolution", `FAIR_EMAIL` = "FairEmail", `FOXMAIL` = "Foxmail", `GEARY` = "Geary", `GNUS` = "Gnus", `HORDE_IMP` = "Horde::IMP", `IBM_NOTES` = "Lotus-Notes", `INCREDIMAIL` = "IncrediMail", `K9_MAIL` = "K-9 Mail", `KMAIL` = "KMail", `KMAIL2` = "kmail2", `KONTACT` = "Kontact", `MAILBIRD` = "Mailbird", `MAILMATE` = "MailMate", `MAILSPRING` = "Mailspring", `MICROSOFT_OUTLOOK` = "Microsoft Outlook", `MICROSOFT_OUTLOOK_MAC` = "MacOutlook", `MUTT` = "Mutt", `NAVER_MAILAPP` = "NaverMailApp", `NEWTON` = "Newton", `NINE` = "Nine", `NYLAS_MAIL` = "NylasMail", `OUTLOOK_EXPRESS` = "Outlook-Express", `PEGASUS_MAIL` = "Pegasus Mail", `POCOMAIL` = "PocoMail", `POLYMAIL` = "Polymail", `POSTBOX` = "Postbox", `PROTON_MAIL` = "ProtonMail", `PROTON_MAIL_BRIDGE` = "ProtonMail Bridge", `QUALA_MAIL` = "Quala", `R2MAIL2` = "R2Mail2", `RAINLOOP` = "RainLoop", `ROUNDCUBE` = "Roundcube Webmail", `SAMSUNG_EMAIL` = "SamsungEmail", `SPARK_MAIL` = "SparkDesktop", `SPARROW` = "Sparrow", `SPICEBIRD` = "Spicebird", `SQUIRRELMAIL` = "SquirrelMail", `SYLPHEED` = "Sylpheed", `THE_BAT` = "The Bat!", `THUNDERBIRD` = "Thunderbird", `TROJITA` = "Trojita", `TURNPIKE` = "Turnpike", `TUTANOTA` = "tutanota-desktop", `WANDERLUST` = "Wanderlust", `WINDOWS_LIVE_MAIL` = "Windows-Live-Mail", `YAHOO_MAIL` = "Yahoo Mail", `YAHOO_MAIL_IOS` = "Yahoo Mail", `ZIMBRA` = "Zimbra", `ZOHO_MAIL` = "ZohoMail-Desktop"

### Extension.BrowserName.Fetcher (65 keys)

`AHREFS_SITEAUDIT` = "AhrefsSiteAudit", `AMAZON_NOVA_ACT` = "NovaAct", `AMAZON_USER` = "Amzn-User", `ANTHROPIC_CLAUDE_USER` = "Claude-User", `ASANA` = "Asana", `BETTER_UPTIME_BOT` = "Better Uptime Bot", `BITLY_BOT` = "bitlybot", `BLUESKY` = "Bluesky", `BUFFER_LINKPREVIEWBOT` = "BufferLinkPreviewBot", `COHERE_AI` = "Cohere-AI", `DISCORD_BOT` = "Discordbot", `DUCKDUCKGO_ASSISTBOT` = "DuckAssistBot", `FEEDLY` = "Feedly", `FLIPBOARD_PROXY` = "FlipboardProxy", `GOOGLE_CHROME_LIGHTHOUSE` = "Lighthouse", `GOOGLE_DOCS` = "GoogleDocs", `GOOGLE_FEEDFETCHER` = "FeedFetcher-Google", `GOOGLE_GEMINI_DEEP_RESEARCH` = "Gemini-Deep-Research", `GOOGLE_IMAGEPROXY` = "GoogleImageProxy", `GOOGLE_PAGERENDERER` = "Google-PageRenderer", `GOOGLE_READ_ALOUD` = "Google-Read-Aloud", `GOOGLE_PRODUCER` = "GoogleProducer", `GOOGLE_SITE_VERIFICATION` = "Google-Site-Verification", `HUBSPOT_PAGE_FETCHER` = "HubSpot Page Fetcher", `IFRAMELY` = "Iframely", `KAKAOTALK_SCRAP` = "kakaotalk-scrap", `KEYBASE_BOT` = "KeybaseBot", `META_EXTERNALFETCHER` = "meta-externalfetcher", `META_WHATSAPP` = "WhatsApp", `MICROSOFT_BINGPREVIEW` = "BingPreview", `MICROSOFT_PREVIEW` = "MicrosoftPreview", `MISTRALAI_USER` = "MistralAI-User", `MOONSHOT_KIMI_USER` = "Kimi-User", `MOZ_ROGERBOT` = "rogerbot", `NAVER_BLUENO` = "Blueno", `OPENAI_CHATGPT_USER` = "ChatGPT-User", `PERPLEXITY_USER` = "Perplexity-User", `PINTEREST_BOT` = "Pinterestbot", `SEMRUSH_SITEAUDITBOT` = "SiteAuditBot", `SLACK_BOT` = "Slackbot", `SLACK_BOT_LINKEXPANDING` = "Slackbot-LinkExpanding", `SLACK_IMGPROXY` = "Slack-ImgProxy", `SNAP_URL_PREVIEW` = "Snap URL Preview", `SKYPE_URIPREVIEW` = "SkypeUriPreview", `TELEGRAM_BOT` = "TelegramBot", `UPTIMEROBOT` = "UptimeRobot", `UPTIMEBOT` = "UptimeBot", `VERCEL_FAVICON_BOT` = "vercel-favicon-bot", `VERCEL_SCREENSHOT_BOT` = "vercel-screenshot-bot", `VERCEL_BOT` = "Vercelbot", `VERCEL_FLAGS` = "vercelflags", `VERCEL_TRACING` = "verceltracing", `VIRUSTOTAL` = "virustotal", `WARD_BOT` = "WARDBot", `X_TWITTERBOT` = "Twitterbot", `YANDEX_CALENDAR` = "YandexCalendar", `YANDEX_DIRECT` = "YandexDirect", `YANDEX_DIRECTDYN` = "YandexDirectDyn", `YANDEX_DIRECTFETCHER` = "YaDirectFetcher", `YANDEX_FORDOMAIN` = "YandexForDomain", `YANDEX_PAGECHECKER` = "YandexPagechecker", `YANDEX_SEARCHSHOP` = "YandexSearchShop", `YANDEX_SITELINKS` = "YandexSitelinks", `YANDEX_USERPROXY` = "YandexUserproxy", `ZOOM_BOT` = "Zoombot"

### Extension.BrowserName.InApp (15 keys)

`CHATGPT` = "ChatGPT", `DISCORD` = "Discord", `EVERNOTE` = "Evernote", `FIGMA` = "Figma", `FLIPBOARD` = "Flipboard", `MATTERMOST` = "Mattermost", `TEAMS` = "Teams", `NOTION` = "Notion", `POSTMAN` = "Postman", `RAMBOX` = "Rambox", `ROCKETCHAT` = "Rocket.Chat", `SLACK` = "Slack", `TIKTOK_LITE` = "TikTok Lite", `VSCODE` = "VS Code", `YAHOO_JAPAN` = "Yahoo! Japan"

### Extension.BrowserName.Library (35 keys)

`ADOBE_AIR` = "AdobeAIR", `AIOHTTP` = "aiohttp", `APACHE_HTTPCLIENT` = "Apache-HttpClient", `AXIOS` = "axios", `BUN` = "Bun", `DART` = "Dart", `DENO` = "Deno", `GO_HTTP_CLIENT` = "go-http-client", `GOT` = "got", `GUZZLEHTTP` = "GuzzleHttp", `HACKNEY` = "hackney", `HTTP_RB` = "http.rb", `JAVA` = "Java", `JAVA_HTTPCLIENT` = "Java-http-client", `JETTY` = "Jetty", `JSDOM` = "jsdom", `LIBWWW_PERL` = "libwww-perl", `LUA_RESTY_HTTP` = "lua-resty-http", `NEEDLE` = "Needle", `NUTCH` = "Nutch", `NODE_FETCH` = "node-fetch", `NODE_JS` = "Node.js", `NODE_SUPERAGENT` = "node-superagent", `OKHTTP` = "OkHttp", `OCAML_COHTTP` = "ocaml-cohttp", `PHP_CRAWL` = "phpcrawl", `PHP_SOAP` = "PHP-SOAP", `POSTMAN_RUNTIME` = "PostmanRuntime", `PYTHON_HTTPX` = "python-httpx", `PYTHON_URLLIB` = "python-urllib", `PYTHON_URLLIB3` = "python-urllib3", `PYTHON_REQUESTS` = "python-requests", `REST_CLIENT` = "rest-client", `SCRAPY` = "Scrapy", `UNDICI` = "undici"

### Extension.DeviceVendor.Vehicle (6 keys)

`BMW` = "BMW", `BYD` = "BYD", `JEEP` = "Jeep", `RIVIAN` = "Rivian", `TESLA` = "Tesla", `VOLVO` = "Volvo"

The aliases Browser, CPU, Device, Vendor, Engine and OS are the identical objects listed above.
