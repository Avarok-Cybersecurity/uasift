# 08: `withClientHints()`

`withClientHints()` refines a result using User-Agent Client Hints, as defined by the W3C/WICG UA-CH
specification and the `Sec-CH-UA-*` request headers on MDN.

2.0.11 has two sources of hints:

- **HTTP headers**, when the parser was given a headers object (01-api §3, §7). This path is
  synchronous.
- **`window.navigator.userAgentData`**, when it exists (browsers). This path is asynchronous and
  returns a Promise.

Section 2 specifies the header path. The rules below were written by the spec author and are
implemented by the lab model. Across 6,418 header cases recorded from 2.0.11, the model agrees on
every field: see the Agreement section and `golden/client-hints.jsonl.gz`.

## 1. Where it can be called and what it returns

- `withClientHints` is on the IResult and on every component object (01-api §4).
- **No `window.navigator.userAgentData`** (for example Node):
  - it mutates the object it is called on and returns that same object, synchronously;
  - with no headers, or with headers that carry no client hints, nothing changes.
- **With `window.navigator.userAgentData`:** it returns a Promise. That Promise resolves to an object
  refined from `navigator.userAgentData.getHighEntropyValues(...)` (section 3).
- On a component object, the refinement is computed the same way, and only that component's fields
  appear on the returned object. Probe: `new UAParser(headers).getBrowser().withClientHints()` gives
  the browser fields of the full refinement.

## 2. Header path

### 2.1 Reading headers

These header names are read, case-insensitively:

- `user-agent`
- `sec-ch-ua`
- `sec-ch-ua-full-version-list`
- `sec-ch-ua-mobile`
- `sec-ch-ua-model`
- `sec-ch-ua-platform`
- `sec-ch-ua-platform-version`
- `sec-ch-ua-arch`
- `sec-ch-ua-bitness`
- `sec-ch-ua-form-factors`

If several keys differ only in case, the last one in property order wins. An array value is joined
with `", "`. 01-api §7 gives the plain-object and `Headers` rules.

Before use, every client-hint value is **cleaned**:

1. Delete every `"`, together with one backslash directly before it if present.
2. Delete leading whitespace.
3. Keep the first 500 UTF-16 code units.

### 2.2 Starting point

The starting point is the result of parsing the `user-agent` header, using the instance's
extensions. When that header is missing, the UA is `""` and the result starts empty.

The steps below then run in this order: browser, CPU, device type from `mobile`, model, form
factors, OS.

### 2.3 Browser and engine version from the brand list

The brand list is taken from `sec-ch-ua-full-version-list` if, after cleaning, that value is
non-empty. Otherwise it comes from `sec-ch-ua`. If neither gives a value, this step does nothing.

**Parsing the list.**

- Split it on a comma followed by optional whitespace.
- Split each item at the first `;v=`. The part before is the brand. The part after is the version,
  which is undefined if there is no `;v=`.

Let `uaName` be the browser name before this step. Walk the brands in order:

1. Skip a brand that matches `/not.a.brand/i`.
2. If the brand is exactly `Chromium`, set `engine.version` to its version. This happens whether or
   not the browser is changed, and the engine name is left as it was.
   - Probe: a Firefox UA with brands `Chromium;v=120, Google Chrome;v=120` gives engine
     `Gecko 120`, and the browser stays Firefox 120.0.
3. Map the brand to a name with this table. The comparison is case-insensitive. A brand not in the
   table is used as written.

   | Brand | Name |
   |---|---|
   | Google Chrome | Chrome |
   | Microsoft Edge | Edge |
   | Microsoft Edge WebView2 | Edge WebView2 |
   | Android WebView | Chrome WebView |
   | HeadlessChrome | Chrome Headless |
   | HuaweiBrowser | Huawei Browser |
   | Miui Browser | MIUI Browser |
   | OperaMobile | Opera Mobi |
   | YaBrowser | Yandex |

   - **Quirk:** an empty brand (`"";v="1"`) gives a name that is the object `{brand: "", version: "1"}`,
     not a string. Reproduce this exactly.
4. Call a name **generic** if it contains `Chrom`. The match is case-sensitive.
5. Decide whether this brand is applied:
   - **if no brand has been applied yet:** apply it when `uaName` is undefined, or `uaName` contains
     `Chrom`, or the name is not generic;
   - **once a brand has been applied:** apply it only when either
     - the current browser name contains `Chrom` and the brand is not `Chromium`, or
     - the current browser name is `Edge` and the brand contains `WebView2`.
6. Applying a brand sets `browser.name` to the name and `browser.version` to the brand version.
   `browser.major` is recomputed (02 §4.1). `browser.type` is not touched.

After the walk: if any brand was applied, the final name is `Chrome`, and the mobile hint is set
(2.5), the name becomes `Mobile Chrome`.

Examples (`ua` abbreviates a desktop or Android Chrome 120 UA):

| Headers | browser before | browser after | engine after |
|---|---|---|---|
| Windows `ua`; `sec-ch-ua: "Not_A Brand";v="8", "Chromium";v="120", "Microsoft Edge";v="120"` | Chrome 120.0.0.0 | Edge 120 | Blink 120 |
| Windows `ua`; full-version-list `"Chromium";v="120.0.6099.71", "Google Chrome";v="120.0.6099.71"`, plus `sec-ch-ua` | Chrome 120.0.0.0 | Chrome 120.0.6099.71 | Blink 120.0.6099.71 |
| Android `ua`; `"Chromium";v="120", "Google Chrome";v="120"`; `sec-ch-ua-mobile: ?1` | Mobile Chrome 120.0.0.0 | Mobile Chrome 120 | Blink 120 |
| Edge UA; `"Microsoft Edge";v="120", "Microsoft Edge WebView2";v="120"` | Edge 120.0.0.0 | Edge WebView2 120 | unchanged |
| no `user-agent`; `"Brave";v="120", "Chromium";v="120"` | `{}` | Brave 120 | `{version: "120"}` |

### 2.4 CPU

If the cleaned `sec-ch-ua-arch` is non-empty:

1. Build the string `<arch>` + `64` (only when the cleaned `sec-ch-ua-bitness` is exactly `64`) + `;`.
2. Run that string through the CPU rules (07 plus any extension `cpu` groups), **without** the
   500-character cut.
3. If that run gives an architecture, it replaces `cpu.architecture`. Otherwise the field is left as
   it was.

Example: `arm` with bitness `64` gives `arm64`.

### 2.5 Mobile

If `sec-ch-ua-mobile` contains `?1`, then `device.type` becomes `mobile`.

### 2.6 Model

If the cleaned `sec-ch-ua-model` is non-empty:

1. `device.model` becomes that value.
2. Run the device rules (06 plus extension `device` groups) on the string `droid 9; <model>)`, without
   the cut.
3. Copy its `vendor` into `device.vendor` only if `device.vendor` is still undefined. Copy its `type`
   into `device.type` only if `device.type` is still undefined.

Example: model `SM-S918B` gives vendor `Samsung`.

### 2.7 Form factors

This step runs when the cleaned `sec-ch-ua-form-factors` is non-empty, or when the raw header value is
exactly `""`.

1. Split the cleaned value on commas.
2. Take the first item whose trimmed, lower-cased value appears in the table below.
3. `device.type` becomes the mapped value. If no item maps, it becomes **undefined**, even if a UA rule
   or step 2.5 had set it.

| Form factor | type |
|---|---|
| Tablet | tablet |
| EInk | tablet |
| Mobile | mobile |
| Automotive | embedded |
| Watch | wearable |
| XR | xr |
| VR | xr |

`Desktop` maps to nothing. Probe: an Android "Mobile" UA with `sec-ch-ua-form-factors: "Desktop"`
loses `type: "mobile"`.

The singular `sec-ch-ua-form-factor` header is ignored.

### 2.8 OS

If the cleaned `sec-ch-ua-platform` is non-empty:

- `os.name` becomes the platform, as written.
- `os.version` becomes the cleaned `sec-ch-ua-platform-version`, which may be undefined. The one
  exception is `Windows`: the version is `"11"` when the major part of the platform version (02 §4.1)
  is 13 or more, and `"10"` otherwise. "Otherwise" includes a missing platform version.

Examples:

- `Windows` with `15.0.0` gives Windows 11.
- `Windows` with no version gives Windows 10.
- `macOS` with `14.2.1` gives macOS 14.2.1.

## 3. `navigator.userAgentData` path (browsers)

When `window.navigator.userAgentData` exists, `withClientHints()` does the following:

1. It calls `navigator.userAgentData.getHighEntropyValues` once, with exactly this array:
   `["brands","fullVersionList","mobile","model","platform","platformVersion","architecture","formFactors","bitness"]`.
2. It returns a Promise for the refined object.

The values correspond to the headers as follows:

| Header | Value |
|---|---|
| `sec-ch-ua` | `brands` |
| `sec-ch-ua-full-version-list` | `fullVersionList` (arrays of `{brand, version}`) |
| `sec-ch-ua-mobile` | `mobile` (boolean) |
| `sec-ch-ua-model` | `model` |
| `sec-ch-ua-platform` | `platform` |
| `sec-ch-ua-platform-version` | `platformVersion` |
| `sec-ch-ua-arch` | `architecture` |
| `sec-ch-ua-bitness` | `bitness` |
| `sec-ch-ua-form-factors` | `formFactors` (array) |

The same refinement rules apply. One probe with a faked navigator (Chrome 120 on Android, Pixel 7, arm
64-bit, platform version 14.0.0) gave:

`{browser: Mobile Chrome 120.0.6099.71, cpu: arm64, device: {type: mobile, model: "Pixel 7", vendor: "Google"}, engine: Blink 120.0.6099.71, os: Android 14.0.0}`

That is the header-path result for the same values.

The navigator data is applied **even when the result's UA is not the navigator's UA**. Probe:
`new UAParser('<a Firefox UA>').getResult().withClientHints()` in that faked browser resolved to:

- browser Firefox 120.0, unchanged because `uaName` is not generic;
- engine `Gecko 120.0.6099.71`;
- `os: Android 14.0.0`;
- the Pixel device and arm64 CPU from the hints.

`withFeatureCheck()` is separate and does not read `userAgentData` brands. 09-helpers-and-detection.md
§5 describes it.

## Agreement

- `golden/client-hints.jsonl.gz` holds 6,418 lines, each `{src, headers, out}`. `out` is
  `UAParser(headers).withClientHints()` in Node.
  - 418 lines come from targeted probes (`src` = `probe:<file>:<label>`).
  - 6,000 lines are seeded fuzz combinations of the headers in 2.1, with real-world UAs, brand lists,
    models and platforms (`src` = `fuzz:<n>`).
- A model implementing section 2 agrees on all 6,418 lines on every field.
- alpha.3 (MIT) also has `withClientHints`. Its rules differ. For example, on one probe
  alpha.3 ignored `sec-ch-ua-form-factors` and did not copy the `Chromium` brand version into
  `engine.version`. Both versions mapped Windows platform version 15.0.0 to Windows 11. Follow this
  file, not alpha.3.

## Not determined

- The navigator path was probed with one faked `userAgentData` object. Its edge cases, such as
  `getHighEntropyValues` rejecting or missing fields, are not pinned down. The header-path rules are
  the best available description.
- `sec-ch-ua-wow64` and `sec-ch-ua-full-version` (singular) had no observable effect in the probes.
  The author assumes both are ignored.
