# 02: Regex maps, extensions and the ten built-in extension objects

This file covers three things:

- the regex-map format;
- how extensions are passed and merged;
- every built-in extension object exported by `ua-parser-js/extensions`.

The core rule tables (03 to 07) use the same engine, so read this file before them.

Unless a passage says otherwise, every statement below was established by black-box probes of
2.0.11. The probe inputs are shown so that each can be re-run.

## 1. What an extension is

An extension is a plain object. Its keys are component names: `browser`, `cpu`, `device`, `engine`
or `os`. Each value is a **regex map**. A regex map is a flat array that alternates two kinds of
entry:

```
[ regexList_1, propList_1, regexList_2, propList_2, ... ]
```

- A `regexList` is an array of `RegExp` objects. Together with the `propList` that follows it, it
  forms one **group**.
- A `propList` is an array of **prop entries**. Section 4 gives their forms.

The `.d.ts` names this type `RegexMap` and names a prop entry `UAParserProps`. Those names are
interface only. The runtime never checks types: a wrong shape gives the effects listed in section 2.

## 2. Accepted, ignored and failing shapes

| Input | Effect |
|---|---|
| a component value that is not an array, e.g. `{browser: 5}` as the only extension | ignored; the core parses normally |
| a regex map of odd length (a final regex list with no prop list) | the incomplete final group is ignored |
| a key other than the five component names | ignored |
| `useExtension(undefined)`, `useExtension('x')` | no-op; returns the instance |
| an element of a regex list that is not a RegExp | throws `TypeError` when that group is reached during a parse (01-api §6 gives the message) |
| in an array of extensions, a later element whose component value is not an array, or is `null` | throws `TypeError` at parse time (01-api §6) |

Errors happen at parse time, from `getResult()`, `getBrowser()` and so on, or from the function call.
They never happen at construction.

## 3. Matching, ordering and merging

### 3.1 One component

For each component, the parser walks an ordered list of groups. The list is the extension groups
followed by the built-in groups for that component.

1. Take the groups in order. For each group, try its regexes **in list order**.
2. The first regex that matches decides. Only one regex of one group is ever used. Later regexes in
   the same group are not tried, even if they would match further left in the string.
   - Probe: with the list `[/(chrome)/i, /(zz)/i]` on a UA containing both `Chrome/120` and a trailing
     `zz`, the name is `"Chrome"`.
   - With the list reversed, `[/(zz)/i, /(chrome)/i]`, the name is `"zz"`.
3. The props of that group are applied to the captures of that match (section 4). Parsing of this
   component then **stops**. In particular, when an extension group matches, no built-in rule fills
   in the fields that the extension left empty.
   - Probe: `UAParser('Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/120.0.0.0 Safari/537.36 zz', {browser: [[/zz/i], ['name']]}).browser`
     is `{}`.
   - The regex matched but has no capture group, so `name` is unset, and the core's Chrome rule never
     runs.
4. If no group matches, the component stays empty, which serialises as `{}`.

Each component is independent. An extension that has only an `os` key leaves `browser` to the
built-in rules.

The regex flags are honoured as written. A pattern without `i` is case-sensitive: `/(ZZ)/` does not
match `zz`. A `g` flag makes no observable difference for single parses.

### 3.2 Several extensions

| How the extensions arrive | Order in which their groups are tried |
|---|---|
| one extension object `E` | `E`, then the built-ins |
| an array `[A, B]` (constructor or function call) | **`B` before `A`**, then the built-ins |
| constructor `A`, then `.useExtension(B)` | `B`, `A`, then the built-ins |
| `.useExtension(A)`, then `.useExtension(B)` | `B`, `A`, then the built-ins |
| `.useExtension([A, B])` | `B`, `A`, then the built-ins |

In other words, a later element of an array, and a later `useExtension` call, take precedence.
`useExtension` is cumulative: it never removes what was there before.

Probe: two extensions `A` and `B`, both `{browser: [[/(zz)/i], ['name', ['version', X]]]}`, with
X = `'A'` and `'B'` respectively. Every form in the table returns version `"B"`.

Within one extension object, groups keep their own order.

When the first element of an array is itself an array, as in `[[A], B]`, the whole value is not
recognised as extensions. Section 3 of 01-api explains how arguments are told apart.

### 3.3 Where the extension list lives

The merged list is per instance. The function call `UAParser(ua, ext)` builds a temporary instance.
The CLI (10-cli.md) uses `[Bots, Emails, ExtraDevices, InApps, Vehicles]`, so under 3.2 `Vehicles`
is tried first and `Bots` last.

## 4. Prop entries

Let the match have captures `$1, $2, ...`. The i-th prop entry (counting from 1) is paired with
capture `$i`. Every entry consumes one capture position, including the fixed-value forms that ignore
it.

For example, `[[NAME, 'Flip Player'], VERSION]` paired with `/(flrp)\/([\w\.-]+)/i` takes the
version from `$2`.

| Entry form | Effect on the component |
|---|---|
| `'key'` (a string) | `key = $i`. An empty capture (`''`) and a missing capture (`undefined`) both leave the key unset. |
| `['key', value]` where `value` is not a function | `key = value`, whatever `$i` is. The value is kept as given, so `['type', '']` sets `type` to `""`. |
| `['key', fn]` | `key = fn.call(component, $i)`. `fn` receives the raw capture, which may be `''` or `undefined`. If `fn` returns `undefined`, the key stays unset. `this` is the component object being filled. |
| `['key', fn, arg]` | `key = fn($i, arg)`. The built-in tables use this to look a value up in a mapping table. |
| `['key', regex, replacement]` | if `$i` is `''` or `undefined`, the key stays unset; otherwise `key = $i.replace(regex, replacement)` |
| `['key', regex, replacement, fn]` | as above, then `key = fn(replaced)` |
| `['key', a, b, c, extra]` | a fifth element is ignored |
| `['key']` (one element) | sets nothing |
| `[]` (empty array) | sets the key `""` to the value of `$i` (probe: `{"": "zz"}`) |
| a string prop list instead of an array, e.g. `'ab'` | iterated character by character: `'a'` takes `$1`, `'b'` takes `$2` |

The keys are not checked. `['foo', ...]` on `browser` creates `browser.foo`. An extension may also
set keys that a component does not normally have, for example `vendor` on `device` through a fixed
value.

Probes, each on a UA ending in `zz-1`:

- `[['name', /-/, '_']]` paired with `/(zz-1)/i` gives `name: "zz_1"`.
- `[['name', /zz/, 'ZZ', s => s.toUpperCase()]]` gives `"ZZ-1"`.

### 4.1 `browser.major`

`major` is never taken from a prop directly. After the props of the deciding group have been
applied, `major` is recomputed from `version`:

1. If `version` is not a string, `major` is left unset.
2. Otherwise, delete every character that is not a digit or `.`.
3. Take the part before the first `.`. That part may be the empty string.

| version | major |
|---|---|
| `"120.0.6099.71"` | `"120"` |
| `"10_3"` | `"103"` |
| `".5"` | `""` |
| `"abc"` | `""` |
| `"v1_2"` | `"12"` |
| `"r123"` | `"123"` |

Any `major` set by a prop is overwritten by this step:
`['name', ['version', '9.1'], ['major', '7']]` gives major `"9"`.

This is how 1.0.42 and alpha.3 already behave (`majorize`). It applies to extensions and built-ins
alike.

## 5. The built-in extension objects

`require('ua-parser-js/extensions')` exports exactly these ten names, in this order:

`Bots, CLIs, Crawlers, ExtraDevices, Emails, Fetchers, InApps, Libraries, MediaPlayers, Vehicles`

Each object is frozen (`Object.isFrozen` is `true`). The component keys are as follows:

| Object | Keys | `type` set on browser | Compared with alpha.3 (MIT) |
|---|---|---|---|
| Bots | `browser`, `os` | varies (see 5.1) | rewritten: now a composite |
| CLIs | `browser` | `"cli"` | extended |
| Crawlers | `browser` | `"crawler"` | new |
| ExtraDevices | `device` | none (sets device type) | alpha.3 minus one rule |
| Emails | `browser` | `"email"` | extended |
| Fetchers | `browser`, `os` | `"fetcher"` | new |
| InApps | `browser` | `"inapp"` | new (alpha.3's `Apps` is gone) |
| Libraries | `browser` | `"library"` | new (alpha.3's `Modules` is gone) |
| MediaPlayers | `browser` | `"mediaplayer"` | alpha.3, reordered and extended |
| Vehicles | `device` | none (sets device vendor and model) | new |

alpha.3 exported `Apps` and `Modules`. 2.0.11 does not.

### 5.1 Bots is a composite

`Bots` behaves exactly like one extension whose groups are, in order:

1. the `browser` groups of `CLIs`;
2. then those of `Fetchers`;
3. then those of `Crawlers`;
4. then those of `Libraries`.

Its `os` key is the `os` map of `Fetchers`. So a UA that Bots recognises gets the `type` of the
object the rule comes from: `"cli"`, `"fetcher"`, `"crawler"` or `"library"`. 2.0.11's Bots never
sets the alpha.3 type `"bot"`.

Evidence:

- On 4,422 extension-corpus UAs plus 4,000 token-fuzz UAs, this composition agrees with 2.0.11's
  `Bots` on every field.
- Ordering probes pin the sequence. For example, a UA holding a Fetchers token to the right of a
  Crawlers token gets the fetcher, because Fetchers comes earlier.

### 5.2 ExtraDevices

ExtraDevices is the alpha.3 `ExtraDevices` object (alpha.3 `src/extensions/ua-parser-extensions.js`,
L44 to L118, MIT), unchanged except that the Zeki tablet group (alpha.3 L87 to L88) is **removed**.

- Probe: `Mozilla/5.0 (Linux; Android 4.1.1; Zeki TB782b Build/JRO03C)` gives no Zeki device in
  2.0.11. The core's own result is kept.

The full table is repeated in section 6 for convenience.

### 5.3 The other objects

Section 6 gives the ordered tables, written in the same notation as 03 to 07. The patterns were
written by the spec author to fit the probes. The CLIs, Emails and MediaPlayers groups start from the
alpha.3 objects (MIT), which the implementer may open. Everything else comes from probing.

The tables are exact in this sense: a model that implements them agrees with 2.0.11 on every field of
every line of `golden/extensions.jsonl.gz`, under each extension separately and under the `cli` and
`all` combinations. That covers 93,216 lines, including the crafted, MIT-test and fuzz lines.

Facts that a table cannot show on its own:

- **Libraries** rules that begin with `^` depend on the UA being left-trimmed (01-api §3). For
  example, `"  axios/1"` gives `axios`.
- **Crawlers**, rule 1, first regex: a token from this list counts only when it is followed by `/`
  and a non-empty version.
  - `duckduckbot/1` gives `duckduckbot` 1.
  - `duckduckbot`, `duckduckbot/`, `duckduckbot/;` and `duckduckbot-1` give nothing from this regex.
- **Crawlers**: `360spider-1` gives the name `"360spider-"`. The hyphen is part of the name.
- **MediaPlayers**: the bare token `mplayer` is one alternative of the name-only group (rule 27). The
  leftmost token in the UA wins among that group's alternatives:
  - `"inlight radio( gnomemplayer"` gives `inlight radio`;
  - `"gnomemplayer(abc ocms-bot"` gives `mplayer`.
- **MediaPlayers**, versioned mplayer forms: rules 15, 24 and 25 come before `flrp` (26) and the
  name-only group (27).
  - `"xmplayer flrp/1"` gives `mplayer` with version `"flrp"`.
  - `"flrp/1 xmplayer"` gives `Flip Player` 1.
- **Fetchers `os`**: in `WhatsApp/<version> <c>`, the OS is `Android` when `c` is exactly the
  uppercase letter `A`. Any other single word character gives `iOS`.
  - `WhatsApp/2.1 A` and `WhatsApp/2.1 Android` give Android.
  - `WhatsApp/2.1 a`, `... i` and `... I` give iOS.
- **InApps**: `chatgpt` counts only at the start of the (left-trimmed) UA. It is followed by `/` or a
  space and a version made of word characters, `.` and `-`.
  - `"ChatGPT 1.2-b_c"` gives version `"1.2-b_c"`.
  - `"Mozilla/5.0 ChatGPT/1.2"` gives nothing.
- **InApps**: `chatlyio/<digits and dots>` gives the name `"Slack"`.
- **Vehicles**: Tesla is not in Vehicles. The core recognises Tesla (06-device.md).

## 6. Ordered tables

The notation:

- `name ← $1` means "set `name` to capture 1 (unset if empty)".
- `type = "cli"` is a fixed value.
- `X with /re/ → "s"` is the replace form.

Each extension object lists its keys, then its groups in order. Within a group, the regexes are tried
in the order shown.


### Bots

Composite; see section 5.1. Its groups are the CLIs, Fetchers, Crawlers and Libraries `browser` groups in that order, and its `os` map is the Fetchers `os` map.

### CLIs

Key `browser`:

| # | Regexes, tried in order | Assignments |
|---|---|---|
| 1 | `/(curl\|elinks\|httpie\|lynx\|powershell\|wget)[\/ ]\(?([\w\.-]+)/i` | name ← $1; version ← $2; type = "cli" |

Examples (2.0.11 output for this extension alone; "N golden lines" counts lines decided by that regex):

- 1 (1797 golden lines): `lynx/v1` → `{"name":"lynx","version":"v1","major":"1","type":"cli"}`; `wget 1.1` → `{"name":"wget","version":"1.1","major":"1","type":"cli"}`

### Crawlers

Key `browser`:

| # | Regexes, tried in order | Assignments |
|---|---|---|
| 1 | `/((?:duckduckgo\-favicons\-bot\|onespot\-scraperbot\|sbintuitionsbot\|kimi\-searchbot\|awariosmartbot\|amzn\-searchbot\|perplexitybot\|oai\-searchbot\|awariorssbot\|qualifiedbot\|kangaroo bot\|duckduckbot\|linkedinbot\|surdotlybot\|facebookbot\|borderxbot\|awariobot\|amazonbot\|ahrefsbot\|mojeekbot\|criteobot\|seznambot\|contxbot\|coveobot\|swiftbot\|bravebot\|adidxbot\|kagibot\|bingbot\|mj12bot\|kimibot\|iaskbot\|yepbot\|exabot\|dotbot\|gptbot\|ccbot)\|semrushbot)\/([\w\.-]+)/i`<br>`/(algolia crawler(?: renderscript)?)\/?([\w\.]*)/i`<br>`/(applebot(?:-extended)?)\/?([\w\.]*)/i`<br>`/(baiduspider[-acdefgimnoprsvw]{0,7})\/?([\w\.]*)/i`<br>`/(anthropic-ai\|claude(?:bot\|-searchbot\|-web))\/?([\w\.]*)/i`<br>`/(coccocbot-(?:web\|image))\/([\w\.]+)/i`<br>`/(daum(?:oa(?:-image)?)?\|hubspot crawler)[\/ ]([\w\.]+)/i`<br>`/(facebookexternalhit\|meta\-externalagent\|meta\-externalads\|meta\-webindexer\|facebookcatalog)\/([\w\.]+)/i`<br>`/(googlebot(?:-image\|-news\|-video)?\|google-inspectiontool\|googleother(?:-image\|-video)?\|storebot-google)\/?([\w\.]*)/i`<br>`/(archive\.org_bot\|ia_archiver)\/?([\w\.]*)/i`<br>`/(qwantbot(?:-news)?)[-\w]*\/?([\w\.]*)/i`<br>`/(semrushbot[-abcfimostw]*)\/?([\w\.-]*)/i`<br>`/(sogou orion spider\|sogou news spider\|sogou head spider\|sogou web spider\|sogou pic spider)\/([\w\.]+)/i`<br>`/(y\!j\-asr\|y\!j\-brw)\/([\w\.]+)/i`<br>`/(yandex(?:mobilescreenshotbot\|renderresourcesbot\|accessibilitybot\|additionalbot\|screenshotbot\|mobilebot\|spravbot\|combot\|bot)(?!.*mirrordetector)\|yandex(?:imageresizer\|videoparser\|webmaster\|verticals\|ontodbapi\|favicons\|metrika\|partner\|tracker\|ontodb\|market\|images\|vertis\|blogs\|media\|video\|turbo\|adnet\|news\|rca))\/([\w\.]+)/i`<br>`/(yeti)\/([\w\.]+)/i`<br>`/(cloudflarebrowserrenderingcrawler\|startpageprivateimageproxy\|screaming frog seo spider\|velenpublicwebcrawler\|cloudflare\-autorag\|brightedge crawler\|webzio\-extended\|huggingface\-bot\|audisto crawler\|chatglm\-spider\|magpie\-crawler\|firecrawlagent\|replicate\-bot\|together\-bot\|yisouspider\|runpod\-bot\|linespider\|omgilibot\|twinagent\|freespoke\|cotoyogi\|linerbot\|aihitbot\|pangubot\|timpibot\|fishbot\|blexbot\|diffbot\|xai\-bot\|omgili\|msnbot\|zumbot\|youbot)\/?([\w\.]*)/i` | name ← $1; version ← $2; type = "crawler" |
| 2 | `/ev-crawler\/([\w\.]+)/i` | version ← $1; name = "Headline"; type = "crawler" |
| 3 | `/(yandexbot\/([\w\.]+); mirrordetector)/i` | name ← $1 with /\/[\w\.]+;/ → ""; version ← $2; type = "crawler" |
| 4 | `/(google\-cloudvertexbot\|mediapartners\-google\|adsbot\-google\-mobile\|google\-notebooklm\|google\-extended\|google\-safety\|adsbot\-google\|apis\-google)/i`<br>`/\b(cohere\-training\-data\-crawler\|dataforseobot\|atlassian\-bot\|imagesiftbot\|tiktokspider\|yahoo\! slurp\|seekportbot\|deepseekbot\|aspiegelbot\|turnitinbot\|marginalia\|bytespider\|baidu\-ads\|360spider-?\|petalbot\|proximic\|yacybot\|ai2bot\|webzio\|botify\|teoma\|v0bot\|siteimprove(?=bot\|\.com))/i` | name ← $1; type = "crawler" |

Examples (2.0.11 output for this extension alone; "N golden lines" counts lines decided by that regex):

- 1.1 (320 golden lines): `;mj12bot/v` → `{"name":"mj12bot","version":"v","major":"","type":"crawler"}`; `adidxbot/v1` → `{"name":"adidxbot","version":"v1","major":"1","type":"crawler"}`
- 1.2 (28 golden lines): `Algolia Crawler` → `{"name":"Algolia Crawler","type":"crawler"}`; `Build/x algolia crawler(10.0` → `{"name":"algolia crawler","type":"crawler"}`
- 1.3 (38 golden lines): `APPLEBOT-` → `{"name":"APPLEBOT","type":"crawler"}`; `Build/xapplebot abc` → `{"name":"applebot","type":"crawler"}`
- 1.4 (36 golden lines): `BaiDuSpider` → `{"name":"BaiDuSpider","type":"crawler"}`; `Baiduspider` → `{"name":"Baiduspider","type":"crawler"}`
- 1.5 (36 golden lines): `claudebot` → `{"name":"claudebot","type":"crawler"}`; `anthropic-ai` → `{"name":"anthropic-ai","type":"crawler"}`
- 1.6 (2 golden lines): `Mozilla/5.0 (compatible; coccocbot-web/1.0; +http://help.coccoc.com/searchengine)` → `{"name":"coccocbot-web","version":"1.0","major":"1","type":"crawler"}`; `Mozilla/5.0 (compatible; coccocbot-image/1.0; +http://help.coccoc.com/searchengine)` → `{"name":"coccocbot-image","version":"1.0","major":"1","type":"crawler"}`
- 1.7 (30 golden lines): `;BLOGS: 2.3.4;DAUM/VABC` → `{"name":"DAUM","version":"VABC","major":"","type":"crawler"}`; `(iPhone; iOS 17.0)daum 1image/` → `{"name":"daum","version":"1image","major":"1","type":"crawler"}`
- 1.8 (16 golden lines): `facebookcatalog/1.0` → `{"name":"facebookcatalog","version":"1.0","major":"1","type":"crawler"}`; `meta-externalads/1.1` → `{"name":"meta-externalads","version":"1.1","major":"1","type":"crawler"}`
- 1.9 (183 golden lines): `GoogleOther` → `{"name":"GoogleOther","type":"crawler"}`; `Googlebot/2.2` → `{"name":"Googlebot","version":"2.2","major":"2","type":"crawler"}`
- 1.10 (44 golden lines): `ia_archiver-web.archive.org` → `{"name":"ia_archiver","type":"crawler"}`; `BUILD/XIA_ARCHIVER; X1-ASR(1` → `{"name":"IA_ARCHIVER","type":"crawler"}`
- 1.11 (37 golden lines): ` QWANTBOT: ` → `{"name":"QWANTBOT","type":"crawler"}`; `qwantbot/v10.0` → `{"name":"qwantbot","version":"v10.0","major":"10","type":"crawler"}`
- 1.12 (39 golden lines): `SEMrushBot` → `{"name":"SEMrushBot","type":"crawler"}`; `BUILD/XSEMRUSHBOT(ABC` → `{"name":"SEMRUSHBOT","type":"crawler"}`
- 1.13 (42 golden lines): ` sogou news spider/v2.3.4` → `{"name":"sogou news spider","version":"v2.3.4","major":"2","type":"crawler"}`; `; wv);sogou head spider/10.0` → `{"name":"sogou head spider","version":"10.0","major":"10","type":"crawler"}`
- 1.14 (2 golden lines): `Y!J-ASR/0.1 crawler (http://www.yahoo-help.jp/app/answers/detail/p/595/a_id/42716/)` → `{"name":"Y!J-ASR","version":"0.1","major":"0","type":"crawler"}`; `Y!J-BRW/1.0 crawler (http://help.yahoo.co.jp/help/jp/search/indexing/indexing-15.html)` → `{"name":"Y!J-BRW","version":"1.0","major":"1","type":"crawler"}`
- 1.15 (35 golden lines): `MOZILLA/5.0 (X11; LINUX X86_64) ELECTRON/25.0.1 YANDEXBOT/_10.0` → `{"name":"YANDEXBOT","version":"_10.0","major":"10","type":"crawler"}`; `Mozilla/5.0 (compatible; YandexBot/3.0; +http://yandex.com/bots)` → `{"name":"YandexBot","version":"3.0","major":"3","type":"crawler"}`
- 1.16 (5 golden lines): `; wv) yeti/10.0 iaskbot( ; wv)` → `{"name":"yeti","version":"10.0","major":"10","type":"crawler"}`; `; wv) yeti/r123  msnbot/vr123 Build/x` → `{"name":"yeti","version":"r123","major":"123","type":"crawler"}`
- 1.17 (704 golden lines): `zumbot/` → `{"name":"zumbot","type":"crawler"}`; `diffbot/x1` → `{"name":"diffbot","version":"x1","major":"1","type":"crawler"}`
- 2 (2 golden lines): `Mozilla/5.0 (compatible; ev-crawler/1.0; +https://headline.com/legal/crawler)` → `{"name":"Headline","version":"1.0","major":"1","type":"crawler"}`; `; WV)EV-CRAWLER/_1_2MOZILLA/5.0 (X11; LINUX X86_64) ELECTRON/25.0.1SOGOU PIC SPIDER VERSION R123` → `{"name":"Headline","version":"_1_2MOZILLA","major":"12","type":"crawler"}`
- 3 (1 golden lines): `Mozilla/5.0 (compatible; YandexBot/3.0; MirrorDetector; +http://yandex.com/bots)` → `{"name":"YandexBot MirrorDetector","version":"3.0","major":"3","type":"crawler"}`
- 4.1 (18 golden lines): `Google-Safety` → `{"name":"Google-Safety","type":"crawler"}`; `AdsBot-Google` → `{"name":"AdsBot-Google","type":"crawler"}`
- 4.2 (541 golden lines): `AI2Bot` → `{"name":"AI2Bot","type":"crawler"}`; `360Spider` → `{"name":"360Spider","type":"crawler"}`

### ExtraDevices

Key `device`:

| # | Regexes, tried in order | Assignments |
|---|---|---|
| 1 | `/(nook)[\w ]+build\/(\w+)/i`<br>`/(dell) (strea[kpr\d ]*[\dko])/i`<br>`/(le[- ]+pan)[- ]+(\w{1,9}) bui/i`<br>`/(trinity)[- ]*(t\d{3}) bui/i`<br>`/(gigaset)[- ]+(q\w{1,9}) bui/i`<br>`/(vodafone) ([\w ]+)(?:\)\| bui)/i` | vendor ← $1; model ← $2; type = "tablet" |
| 2 | `/(u304aa)/i` | model ← $1; vendor = "AT&T"; type = "mobile" |
| 3 | `/\bsie-(\w*)/i` | model ← $1; vendor = "Siemens"; type = "mobile" |
| 4 | `/\b(rct\w+) b/i` | model ← $1; vendor = "RCA"; type = "tablet" |
| 5 | `/\b(venue[\d ]{2,7}) b/i` | model ← $1; vendor = "Dell"; type = "tablet" |
| 6 | `/\b(q(?:mv\|ta)\w+) b/i` | model ← $1; vendor = "Verizon"; type = "tablet" |
| 7 | `/\b(?:barnes[& ]+noble \|bn[rt])([\w\+ ]*) b/i` | model ← $1; vendor = "Barnes & Noble"; type = "tablet" |
| 8 | `/\b(tm\d{3}\w+) b/i` | model ← $1; vendor = "NuVision"; type = "tablet" |
| 9 | `/\b(k88) b/i` | model ← $1; vendor = "ZTE"; type = "tablet" |
| 10 | `/\b(nx\d{3}j) b/i` | model ← $1; vendor = "ZTE"; type = "mobile" |
| 11 | `/\b(gen\d{3}) b.+49h/i` | model ← $1; vendor = "Swiss"; type = "mobile" |
| 12 | `/\b(zur\d{3}) b/i` | model ← $1; vendor = "Swiss"; type = "tablet" |
| 13 | `/\b([yr]\d{2}) b/i`<br>`/\b(?:dragon[- ]+touch \|dt)(\w{5}) b/i` | model ← $1; vendor = "Dragon Touch"; type = "tablet" |
| 14 | `/\b(ns-?\w{0,9}) b/i` | model ← $1; vendor = "Insignia"; type = "tablet" |
| 15 | `/\b((nxa\|next)-?\w{0,9}) b/i` | model ← $1; vendor = "NextBook"; type = "tablet" |
| 16 | `/\b(xtreme\_)?(v(1[045]\|2[015]\|[3469]0\|7[05])) b/i` | vendor = "Voice"; model ← $2; type = "mobile" |
| 17 | `/\b(lvtel\-)?(v1[12]) b/i` | vendor = "LvTel"; model ← $2; type = "mobile" |
| 18 | `/\b(ph-1) /i` | model ← $1; vendor = "Essential"; type = "mobile" |
| 19 | `/\b(v(100md\|700na\|7011\|917g).*\b) b/i` | model ← $1; vendor = "Envizen"; type = "tablet" |
| 20 | `/\b(trio[-\w\. ]+) b/i` | model ← $1; vendor = "MachSpeed"; type = "tablet" |
| 21 | `/\btu_(1491) b/i` | model ← $1; vendor = "Rotor"; type = "tablet" |

Examples (2.0.11 output for this extension alone; "N golden lines" counts lines decided by that regex):

- 1.1 (5 golden lines): `Mozilla/5.0 (Linux; Android 4.0.4; NookColor Build/IMM76D) AppleWebKit/537.31 (KHTML, like Gecko) Chrome/26.0.1410.58 Safari/537.31` → `{"type":"tablet","vendor":"Nook","model":"IMM76D"}`; `Mozilla/5.0 (Linux; Android 4.2.2; BN Nook HD Build/JDQ39E) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/32.0.1700.99 Safari/537.36` → `{"type":"tablet","vendor":"Nook","model":"JDQ39E"}`
- 1.2 (12 golden lines): `Dell Streak Android_SDK` → `{"type":"tablet","vendor":"Dell","model":"Streak"}`; `Mozilla/5.0 (Linux; U; Android 3.1; el-gr; Dell Streak 10 Pro Build/HMJ37) AppleWebKit/534.13 (KHTML, like Gecko) Version/4.0 Safari/534.13` → `{"type":"tablet","vendor":"Dell","model":"Streak 10 Pro"}`
- 1.3 (1 golden lines): `Mozilla/5.0 (Linux; Android 4.0; Le Pan TC970 Build/IMM76D) AppleWebKit/534.30 (KHTML, like Gecko) Version/4.0 Safari/534.30` → `{"type":"tablet","vendor":"Le Pan","model":"TC970"}`
- 1.4 (1 golden lines): `Mozilla/5.0 (Linux; Android 4.0; Trinity T101 Build/IMM76D) AppleWebKit/534.30 (KHTML, like Gecko) Version/4.0 Safari/534.30` → `{"type":"tablet","vendor":"Trinity","model":"T101"}`
- 1.5 (1 golden lines): `Mozilla/5.0 (Linux; Android 4.0; Gigaset QV830 Build/IMM76D) AppleWebKit/534.30 (KHTML, like Gecko) Version/4.0 Safari/534.30` → `{"type":"tablet","vendor":"Gigaset","model":"QV830"}`
- 1.6 (20 golden lines): `Build/x vodafone version  Build/x kpr version r123` → `{"type":"tablet","vendor":"vodafone","model":"version "}`; `Android 4.0.3;AppleWebKit/534.30;Build/SmartTabII10_A403_068_120918;Vodafone SmartTab II 10 Build/SmartTabII10_A403_068_120918` → `{"type":"tablet","vendor":"Vodafone","model":"SmartTab II 10"}`
- 2 (96 golden lines): `;U304AA_1` → `{"type":"mobile","vendor":"AT&T","model":"U304AA"}`; `; wv) u304aa 10.0` → `{"type":"mobile","vendor":"AT&T","model":"u304aa"}`
- 3 (143 golden lines): `SIE-A65` → `{"type":"mobile","vendor":"Siemens","model":"A65"}`; `SIE-C55` → `{"type":"mobile","vendor":"Siemens","model":"C55"}`
- 4 (1 golden lines): `Mozilla/5.0 (Linux; Android 5.0; RCT6773W22B Build/LRX21M) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/54.0.2840.85` → `{"type":"tablet","vendor":"RCA","model":"RCT6773W22B"}`
- 5 (1 golden lines): `Mozilla/5.0 (Linux; Android 4.0; Venue 8 3830 Build/IMM76D) AppleWebKit/534.30 (KHTML, like Gecko) Version/4.0 Safari/534.30` → `{"type":"tablet","vendor":"Dell","model":"Venue 8 3830"}`
- 6 (1 golden lines): `Mozilla/5.0 (Linux; Android 4.0; QMV7A Build/IMM76D) AppleWebKit/534.30 (KHTML, like Gecko) Version/4.0 Safari/534.30` → `{"type":"tablet","vendor":"Verizon","model":"QMV7A"}`
- 7 (4 golden lines): `Mozilla/5.0 (Linux; U; Android 2.3.4; en-us; BNTV250A Build/GINGERBREAD) AppleWebKit/533.1 (KHTML` → `{"type":"tablet","vendor":"Barnes & Noble","model":"V250A"}`; `Mozilla/5.0 (Linux; Android 4.0.4; BNTV400 Build/IMM76L) AppleWebKit/537.31 (KHTML, like Gecko) Chrome/26.0.1410.58 Safari/537.31` → `{"type":"tablet","vendor":"Barnes & Noble","model":"V400"}`
- 8 (1 golden lines): `Mozilla/5.0 (Linux; Android 4.0; TM105A Build/IMM76D) AppleWebKit/534.30 (KHTML, like Gecko) Version/4.0 Safari/534.30` → `{"type":"tablet","vendor":"NuVision","model":"TM105A"}`
- 9 (1 golden lines): `Mozilla/5.0 (Linux; Android 4.0; K88 Build/IMM76D) AppleWebKit/534.30 (KHTML, like Gecko) Version/4.0 Safari/534.30` → `{"type":"tablet","vendor":"ZTE","model":"K88"}`
- 10 (1 golden lines): `Mozilla/5.0 (Linux; Android 4.0; NX505J Build/IMM76D) AppleWebKit/534.30 (KHTML, like Gecko) Version/4.0 Safari/534.30` → `{"type":"mobile","vendor":"ZTE","model":"NX505J"}`
- 11 (1 golden lines): `Mozilla/5.0 (Linux; Android 4.0; GEN610 Build/IMM76D) AppleWebKit/534.30 (KHTML, like Gecko) Version/4.0 Safari/534.30 49H` → `{"type":"mobile","vendor":"Swiss","model":"GEN610"}`
- 12 (1 golden lines): `Mozilla/5.0 (Linux; Android 4.0; ZUR708 Build/IMM76D) AppleWebKit/534.30 (KHTML, like Gecko) Version/4.0 Safari/534.30` → `{"type":"tablet","vendor":"Swiss","model":"ZUR708"}`
- 13.1 (9 golden lines): `PANTECH-C180/R01 Browser/Obigo/Q03c` → `{"type":"tablet","vendor":"Dragon Touch","model":"R01"}`; `Mozilla/5.0 (Linux; Android 4.0.4; ZTE R22 Build/IMM76D) AppleWebKit/535.19 (KHTML, like Gecko) Chrome/18.0.1025.166 Mobile Safari/535.19` → `{"type":"tablet","vendor":"Dragon Touch","model":"R22"}`
- 13.2 (1 golden lines): `Mozilla/5.0 (Linux; Android 4.0; DT9138B Build/IMM76D) AppleWebKit/534.30 (KHTML, like Gecko) Version/4.0 Safari/534.30` → `{"type":"tablet","vendor":"Dragon Touch","model":"9138B"}`
- 14 (1 golden lines): `Mozilla/5.0 (Linux; Android 4.0; NS-P16AT10 Build/IMM76D) AppleWebKit/534.30 (KHTML, like Gecko) Version/4.0 Safari/534.30` → `{"type":"tablet","vendor":"Insignia","model":"NS-P16AT10"}`
- 15 (17 golden lines): ` next-abc Build/x` → `{"type":"tablet","vendor":"NextBook","model":"next-abc"}`; `nxa Build/xgigaset/1_2` → `{"type":"tablet","vendor":"NextBook","model":"nxa"}`
- 16 (1 golden lines): `Mozilla/5.0 (Linux; Android 4.0.4; ZTE V70 Build/IMM76I) AppleWebKit/535.19 (KHTML, Like Gecko) Chrome/18.0.1025.166 Safari/535.19` → `{"type":"mobile","vendor":"Voice","model":"V70"}`
- 17 (3 golden lines): `Mozilla/5.0 (Linux; Android 4.0.4; ThL V12 Build/IMM76D) AppleWebKit/535.19 (KHTML, like Gecko) Chrome/18.0.1025.166 Mobile Safari/535.19` → `{"type":"mobile","vendor":"LvTel","model":"V12"}`; `Mozilla/5.0 (Linux; Android 4.0.3; CJ-ThL V11 Build/IML74K) AppleWebKit/535.19 (KHTML, like Gecko) Chrome/18.0.1025.166 Mobile Safari/535.19` → `{"type":"mobile","vendor":"LvTel","model":"V11"}`
- 18 (22 golden lines): `; WV) PH-1 ` → `{"type":"mobile","vendor":"Essential","model":"PH-1"}`; `; wv)ph-1 version 1` → `{"type":"mobile","vendor":"Essential","model":"ph-1"}`
- 19 (1 golden lines): `Mozilla/5.0 (Linux; U; Android 4.0.4; en-us; V700NA Build/IMM76D) AppleWebKit/534.30 (KHTML, like Gecko) Version/4.0 Mobile Safari/534.30` → `{"type":"tablet","vendor":"Envizen","model":"V700NA"}`
- 20 (2 golden lines): `; wv) trio_10.0 Build/x rct r123 Mozilla/5.0 (X11; Linux x86_64) Electron/25.0.1` → `{"type":"tablet","vendor":"MachSpeed","model":"trio_10.0"}`; `Mozilla/5.0 (Linux; Android 4.0; TRIO-7.85 Build/IMM76D) AppleWebKit/534.30 (KHTML, like Gecko) Version/4.0 Safari/534.30` → `{"type":"tablet","vendor":"MachSpeed","model":"TRIO-7.85"}`
- 21 (1 golden lines): `Mozilla/5.0 (Linux; Android 4.0; TU_1491 Build/IMM76D) AppleWebKit/534.30 (KHTML, like Gecko) Version/4.0 Safari/534.30` → `{"type":"tablet","vendor":"Rotor","model":"1491"}`

### Emails

Key `browser`:

| # | Regexes, tried in order | Assignments |
|---|---|---|
| 1 | `/(airmail\|alpine\|aquamail\|balsa\|barca\|bluemail\|canary\|claws mail\|daummail\|emclient\|eudora\|evolution\|fairemail\|foxmail\|geary\|gnus\|horde::imp\|incredimail\|k-9 mail\|kmail2?\|kontact\|lotus-notes\|mailbird\|mailmate\|mailspring\|macoutlook\|mutt\|navermailapp\|newton\|nine\|nylasmail\|pegasus mail\|pocomail\|polymail\|postbox\|proton ?mail bridge\|proton ?mail\|r2mail2\|rainloop\|roundcube webmail\|samsungemail\|sparkdesktop\|sparrow\|spicebird\|squirrelmail\|sylpheed\|the bat!\|thunderbird\|trojita\|turnpike\|tutanota-desktop\|wanderlust\|windows-live-mail\|zohomail-desktop\|(?:microsoft )?outlook(?:-express)?\|yahoo ?(?:mail\|mobile))(?:(?:mail\|messenger).*?mail; \|[\/ ])([\w\.-]+)/i` | name ← $1 with /^Yahoo ?(?:Mail\|Mobile)$/ → "Yahoo Mail"; version ← $2; type = "email" |
| 2 | `/(mail)\/([\w\.]+) cfnetwork/i`<br>`/(zimbra)\/([\w\.-]+)/i` | name ← $1; version ← $2; type = "email" |

Examples (2.0.11 output for this extension alone; "N golden lines" counts lines decided by that regex):

- 1 (1872 golden lines): ` alpine/x1` → `{"name":"alpine","version":"x1","major":"1","type":"email"}`; ` canary x1` → `{"name":"canary","version":"x1","major":"1","type":"email"}`
- 2.1 (1 golden lines): `Mail/53 CFNetwork/711.2.23 Darwin/14.0.0` → `{"name":"Mail","version":"53","major":"53","type":"email"}`
- 2.2 (18 golden lines): `Zimbra/8.8.15` → `{"name":"Zimbra","version":"8.8.15","major":"8","type":"email"}`; ` zimbra/v1 Build/x` → `{"name":"zimbra","version":"v1","major":"1","type":"email"}`

Proton Mail (second probing round, `crafted` lines). In rule 1, `protonmail` and `protonmail bridge` take an optional space after `proton`. The name keeps the UA's spelling.

- `Proton Mail/4.0` gives `{"name":"Proton Mail","version":"4.0","major":"4","type":"email"}`.
- `Proton Mail Bridge/3.0` gives the name `Proton Mail Bridge`.
- `Proton Mail Desktop/1.0` gives the name `Proton Mail` with version `Desktop` and major `""`.
- `Proton-Mail/4` gives `{}`.

### Fetchers

Key `browser`:

| # | Regexes, tried in order | Assignments |
|---|---|---|
| 1 | `/(ahrefssiteaudit\|amzn-user\|asana\|bingpreview\|bitlybot\|blueno\|bufferlinkpreviewbot\|chatgpt-user\|claude-user\|cohere-ai\|discordbot\|duckassistbot\|flipboardproxy\|google-site-verification\|hubspot page fetcher\|iframely\|kakaotalk-scrap\|kimi-user\|linkedinbot\|mastodon\|meta-externalfetcher\|microsoftpreview\|mistralai-user\|perplexity-user\|pinterestbot\|redditbot\|rogerbot\|siteauditbot\|twitterbot\|uptimebot\|uptimerobot\|wardbot\|whatsapp\|yadirectfetcher\|yandexcalendar\|yandexdirectdyn\|yandexdirect\|yandexfordomain\|yandexpagechecker\|yandexsearchshop\|zoombot)\/([\w\.]+)/i`<br>`/(bluesky) cardyb\/([\w\.]+)/i`<br>`/(feedly)(?:bot)?\/([\w\.]+)/i`<br>`/agent-(novaact)\/([\w\.]+)/i`<br>`/(skypeuripreview) preview\/([\w\.]+)/i`<br>`/(slack(?:bot)?(?:-imgproxy\|-linkexpanding)?) ([\w\.]+)/i` | name ← $1; version ← $2; type = "fetcher" |
| 2 | `/(better uptime bot\|feedfetcher-google\|gemini-deep-research\|googledocs\|googleimageproxy\|google-pagerenderer\|google-read-aloud\|googleproducer\|keybasebot\|snap url preview\|telegrambot\|vercel-favicon-bot\|vercel-screenshot-bot\|vercelbot\|vercelflags\|verceltracing\|yandexsitelinks\|yandexuserproxy\|virustotal(?=cloud))/i`<br>`/(lighthouse)$/i` | name ← $1; type = "fetcher" |

Examples (2.0.11 output for this extension alone; "N golden lines" counts lines decided by that regex):

- 1.1 (829 golden lines): `redditbot/1` → `{"name":"redditbot","version":"1","major":"1","type":"fetcher"}`; ` iframely/v` → `{"name":"iframely","version":"v","major":"","type":"fetcher"}`
- 1.2 (1 golden lines): `Mozilla/5.0 (compatible; Bluesky Cardyb/1.1; +mailto:support@bsky.app)` → `{"name":"Bluesky","version":"1.1","major":"1","type":"fetcher"}`
- 1.3 (16 golden lines): `; wv);feedly/10.0` → `{"name":"feedly","version":"10.0","major":"10","type":"fetcher"}`; `FeedlyBot/1.0 (http://feedly.com)` → `{"name":"Feedly","version":"1.0","major":"1","type":"fetcher"}`
- 1.4 (1 golden lines): `Mozilla/5.0 Agent-NovaAct/0.9` → `{"name":"NovaAct","version":"0.9","major":"0","type":"fetcher"}`
- 1.5 (1 golden lines): `Mozilla/5.0 (Windows NT 6.1; WOW64) SkypeUriPreview Preview/0.5` → `{"name":"SkypeUriPreview","version":"0.5","major":"0","type":"fetcher"}`
- 1.6 (21 golden lines): `Build/x slack version r123` → `{"name":"slack","version":"version","major":"","type":"fetcher"}`; `Build/x;slack 1_2;asana-r123` → `{"name":"slack","version":"1_2","major":"12","type":"fetcher"}`
- 2.1 (1215 golden lines): `GOOGLEDOCS_ABC` → `{"name":"GOOGLEDOCS","type":"fetcher"}`; `;googledocs: x1` → `{"name":"googledocs","type":"fetcher"}`
- 2.2 (5 golden lines): `Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36(KHTML, like Gecko) Chrome/69.0.3464.0 Safari/537.36 Chrome-Lighthouse` → `{"name":"Lighthouse","type":"fetcher"}`

Key `os`:

| # | Regexes, tried in order | Assignments |
|---|---|---|
| 1 | `/whatsapp\/[\d\.]+ ([ai])/i` | name ← "Android" if $1 is exactly "A", otherwise "iOS" |

Examples (2.0.11 output for this extension alone; "N golden lines" counts lines decided by that regex):

- 1 (59 golden lines): `WhatsApp/2.16.13 A` → `{"name":"Android"}`; `WhatsApp/2.19.92 i` → `{"name":"iOS"}`

### InApps

Key `browser`:

| # | Regexes, tried in order | Assignments |
|---|---|---|
| 1 | `/\b(discord\|figma\|mattermost\|notion\|postman\|rambox\|rocket\.chat\|slack\|teams)\/([\w\.]+).+?(?:electron\/\|; ios)/i`<br>`/(flipboard)\/([\w\.]+)/i` | name ← $1; version ← $2; type = "inapp" |
| 2 | `/(evernote) windows/i`<br>`/(teams)mobile-(?:ios\|android)/i` | name ← $1; type = "inapp" |
| 3 | `/chatlyio\/([\d\.]+)/i` | version ← $1; name = "Slack"; type = "inapp" |
| 4 | `/appname\/ultralite app_version\/([\w\.]+)/i` | version ← $1; name = "TikTok Lite"; type = "inapp" |
| 5 | `/\) code\/([\w\.]+).+electron\//i` | version ← $1; name = "VS Code"; type = "inapp" |
| 6 | `/jp\.co\.yahoo\.(?:android\.yjtop\|ipn\.appli)\/([\d\.]+)/i` | version ← $1; name = "Yahoo! Japan"; type = "inapp" |
| 7 | `/^(chatgpt)[\/ ]([\w\.-]+)/i` | name ← $1; version ← $2; type = "inapp" |

Examples (2.0.11 output for this extension alone; "N golden lines" counts lines decided by that regex):

- 1.1 (48 golden lines): ` FIGMA/VR123 ELECTRON//V2.3.4` → `{"name":"FIGMA","version":"VR123","major":"123","type":"inapp"}`; `BUILD/X DISCORD/V10.0 (IPHONE; IOS 17.0)` → `{"name":"DISCORD","version":"V10.0","major":"10","type":"inapp"}`
- 1.2 (41 golden lines): `flipboard/10.0` → `{"name":"flipboard","version":"10.0","major":"10","type":"inapp"}`; `;FLIPBOARD/ABC;` → `{"name":"FLIPBOARD","version":"ABC","major":"","type":"inapp"}`
- 2.1 (1 golden lines): `Evernote Windows/308405 (en-US, DDL); Windows/10.0.0 (Win64);` → `{"name":"Evernote","type":"inapp"}`
- 2.2 (1 golden lines): `TeamsMobile-Android` → `{"name":"Teams","type":"inapp"}`
- 3 (1 golden lines): `Chatlyio/2.3.1 (iPhone; iOS 16.0)` → `{"name":"Slack","version":"2.3.1","major":"2","type":"inapp"}`
- 4 (20 golden lines): `appname/ultralite app_version/_r123Build/x` → `{"name":"TikTok Lite","version":"_r123Build","major":"123","type":"inapp"}`; ` appname/ultralite app_version/_1 teams 10.0` → `{"name":"TikTok Lite","version":"_1","major":"1","type":"inapp"}`
- 5 (1 golden lines): `Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Code/1.115.0 Chrome/142.0.7444.265 Electron/39.8.5 Safari/537.36` → `{"name":"VS Code","version":"1.115.0","major":"1","type":"inapp"}`
- 7 (3 golden lines): `chatgpt x1` → `{"name":"chatgpt","version":"x1","major":"1","type":"inapp"}`; `chatgpt/1_2` → `{"name":"chatgpt","version":"1_2","major":"12","type":"inapp"}`

### Libraries

Key `browser`:

| # | Regexes, tried in order | Assignments |
|---|---|---|
| 1 | `/^(apache-httpclient\|axios\|bun\|dart\|deno\|go-http-client\|got\|guzzlehttp\|hackney\|http\.rb\|java(?:-http-client)?\|jetty\|libwww-perl\|lua-resty-http\|needle\|node-fetch\|node\.js\|node-superagent\|okhttp\|ocaml-cohttp\|php-soap\|postmanruntime\|python-(?:httpx\|urllib[23]?\|requests)\|rest-client\|scrapy)\/([\w\.]+)/i`<br>`/(adobeair\|aiohttp\|jsdom)\/([\w\.]+)/i`<br>`/(nutch)-([\w\.-]+)$/i` | name ← $1; version ← $2; type = "library" |
| 2 | `/(node-fetch\|phpcrawl\|undici)/i` | name ← $1; type = "library" |

Examples (2.0.11 output for this extension alone; "N golden lines" counts lines decided by that regex):

- 1.1 (97 golden lines): `deno/r123` → `{"name":"deno","version":"r123","major":"123","type":"library"}`; `scrapy/x1` → `{"name":"scrapy","version":"x1","major":"1","type":"library"}`
- 1.2 (91 golden lines): `; wv) jsdom/1 ` → `{"name":"jsdom","version":"1","major":"1","type":"library"}`; `; wv) jsdom/x1` → `{"name":"jsdom","version":"x1","major":"1","type":"library"}`
- 1.3 (12 golden lines): `Build/xnutch-x1` → `{"name":"nutch","version":"x1","major":"1","type":"library"}`; `agent6/Nutch-1.1` → `{"name":"Nutch","version":"1.1","major":"1","type":"library"}`
- 2 (474 golden lines): `phpcrawl` → `{"name":"phpcrawl","type":"library"}`; `;undici/v1` → `{"name":"undici","type":"library"}`

### MediaPlayers

Key `browser`:

| # | Regexes, tried in order | Assignments |
|---|---|---|
| 1 | `/(applecoremedia\|appletv)\/([\w\.]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 2 | `/(coremedia) v([\w\._]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 3 | `/(ares\|ossproxy\|clementine\|music player daemon\|nexplayer) ([\w\.-]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 4 | `/^(aqualung\|lyssna\|bsplayer)\/([\w\.-]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 5 | `/^(audacious\|audimusicstream\|amarok\|bass\|core\|gnomemplayer\|music on console\|nsplayer\|psp-internetradioplayer\|videos)\/([\w\.-]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 6 | `/^(nero (?:home\|scout))\/([\w\.-]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 7 | `/^(nokia\d+)\/([\w\.-]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 8 | `/^(quicktime\|rma\|radioapp\|radioclientapplication\|soundtap\|totem\|stagefright\|streamium)\/([\w\.-]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 9 | `/^(xbmc\|gvfs\|xine\|xmms\|irapp)\/([\w\.-]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 10 | `/(lg player) ([\d\.]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 11 | `/player\/(lg player) ([\w\.-]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 12 | `/(gstreamer) souphttpsrc.+libsoup\/([\w\.-]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 13 | `/(htc streaming player) [\w_]+ \/ ([\d\.]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 14 | `/(lavf)([\d\.]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 15 | `/(mplayer)(?: \|\/)(?:(?:sherpya-){0,1}svn)(?:-\| )(r\d+(?:-\d+[\w\.-]+))/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 16 | `/ (songbird)\/([\w\.-]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 17 | `/(winamp)3 version ([\w\.-]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 18 | `/(vlc) media player - version ([\w\.]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 19 | `/(vlc)\/([\w\.-]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 20 | `/^(smp)\/([\d\.]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 21 | `/^(foobar2000)\/([\d\.]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 22 | `/^(itunes)\/([\d\.]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 23 | `/com\.(riseupradioalarm)\/([\d\.]*)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 24 | `/(mplayer)(?: \|\/)([\w\.-]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 25 | `/(mplayer) unknown-([\w\.\-]+)/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 26 | `/(flrp)\/([\w\.-]+)/i` | name = "Flip Player"; version ← $2; type = "mediaplayer" |
| 27 | `/(fstream\|nativehost\|queryseekspider\|yourmuze\|media player classic\|nero showtime\|ocms-bot\|tapinradio\|tunein radio\|winamp\|inlight radio\|mplayer)/i` | name ← $1; type = "mediaplayer" |
| 28 | `/(windows)\/([\w\.-]+) upnp\/[\d\.]+ dlnadoc\/[\d\.]+ home media server/i` | name ← $1; version ← $2; type = "mediaplayer" |
| 29 | `/(htc_one_s\|windows-media-player)\/([\w\.-]+)/i` | name ← $1 with /[_-]/g → " "; version ← $2; type = "mediaplayer" |
| 30 | `/(wmplayer)\/([\w\.-]+)/i` | name ← $1 with /-/g → " "; version ← $2; type = "mediaplayer" |
| 31 | `/(rad.io) ([\d\.]+)/i` | name = "rad.io"; version ← $2; type = "mediaplayer" |
| 32 | `/(radio.(?:de\|at\|fr)) ([\d\.]+)/i` | name = "rad.io"; version ← $2; type = "mediaplayer" |

Examples (2.0.11 output for this extension alone; "N golden lines" counts lines decided by that regex):

- 1 (36 golden lines): `AppleTV/1.1` → `{"name":"AppleTV","version":"1.1","major":"1","type":"mediaplayer"}`; ` appletv/v1_2` → `{"name":"appletv","version":"v1_2","major":"12","type":"mediaplayer"}`
- 2 (19 golden lines): ` coremedia version 1` → `{"name":"coremedia","version":"ersion","major":"","type":"mediaplayer"}`; `CoreMedia v1.0.0.12F69 (iPhone; U; CPU OS 8_3 like Mac OS X; en_us)` → `{"name":"CoreMedia","version":"1.0.0.12F69","major":"1","type":"mediaplayer"}`
- 3 (103 golden lines): `ARES 10.0` → `{"name":"ARES","version":"10.0","major":"10","type":"mediaplayer"}`; ` clementine 1` → `{"name":"clementine","version":"1","major":"1","type":"mediaplayer"}`
- 4 (1 golden lines): `BSPlayer/2.68` → `{"name":"BSPlayer","version":"2.68","major":"2","type":"mediaplayer"}`
- 5 (9 golden lines): `amarok/vabc` → `{"name":"amarok","version":"vabc","major":"","type":"mediaplayer"}`; `bass/v10.0 unknown-; 1_2` → `{"name":"bass","version":"v10.0","major":"10","type":"mediaplayer"}`
- 6 (1 golden lines): `Nero Home/1.5.3.0` → `{"name":"Nero Home","version":"1.5.3.0","major":"1","type":"mediaplayer"}`
- 7 (54 golden lines): `Nokia5510/1.0` → `{"name":"Nokia5510","version":"1.0","major":"1","type":"mediaplayer"}`; `Nokia8855/1.0 ()` → `{"name":"Nokia8855","version":"1.0","major":"1","type":"mediaplayer"}`
- 8 (6 golden lines): `QuickTime/7.6` → `{"name":"QuickTime","version":"7.6","major":"7","type":"mediaplayer"}`; `TOTEM/V1_2LG PLAYER-1_2` → `{"name":"TOTEM","version":"V1_2LG","major":"12","type":"mediaplayer"}`
- 9 (5 golden lines): `xmms/abc` → `{"name":"xmms","version":"abc","major":"","type":"mediaplayer"}`; `gvfs/vx1Mozilla/5.0 (X11; Linux x86_64) Electron/25.0.1` → `{"name":"gvfs","version":"vx1Mozilla","major":"1","type":"mediaplayer"}`
- 10 (11 golden lines): `; wv)lg player 1_2` → `{"name":"lg player","version":"1","major":"1","type":"mediaplayer"}`; `LG Player 1.0; Android` → `{"name":"LG Player","version":"1.0","major":"1","type":"mediaplayer"}`
- 13 (28 golden lines): `HTC Streaming Player o2_uk / 1.0 / m7 / 4.1.2` → `{"name":"HTC Streaming Player","version":"1.0","major":"1","type":"mediaplayer"}`
- 14 (3 golden lines): `Lavf52.64.2` → `{"name":"Lavf","version":"52.64.2","major":"52","type":"mediaplayer"}`; `Lavf53.32.100/WinampMPEG/2.8` → `{"name":"Lavf","version":"53.32.100","major":"53","type":"mediaplayer"}`
- 15 (1 golden lines): `MPlayer svn-r34540-4.6.3` → `{"name":"MPlayer","version":"r34540-4.6.3","major":"345404","type":"mediaplayer"}`
- 16 (9 golden lines): `(iPhone; iOS 17.0) songbird/v1` → `{"name":"songbird","version":"v1","major":"1","type":"mediaplayer"}`; `(iPhone; iOS 17.0) gstreamer-2.3.4 songbird/1_2` → `{"name":"songbird","version":"1_2","major":"12","type":"mediaplayer"}`
- 17 (1 golden lines): `Winamp3 version 1.0.0.488` → `{"name":"Winamp","version":"1.0.0.488","major":"1","type":"mediaplayer"}`
- 18 (1 golden lines): `VLC media player - version 1.0.3 Goldeneye - (c) 1996-2009 the VideoLAN team` → `{"name":"VLC","version":"1.0.3","major":"1","type":"mediaplayer"}`
- 19 (24 golden lines): `Build/x vlc/v` → `{"name":"vlc","version":"v","major":"","type":"mediaplayer"}`; `BUILD/XVLC/V1_2` → `{"name":"VLC","version":"V1_2","major":"12","type":"mediaplayer"}`
- 20 (1 golden lines): `SMP/2.3` → `{"name":"SMP","version":"2.3","major":"2","type":"mediaplayer"}`
- 21 (2 golden lines): `foobar2000/1.2.3` → `{"name":"foobar2000","version":"1.2.3","major":"1","type":"mediaplayer"}`; `foobar2000/1.1.14a` → `{"name":"foobar2000","version":"1.1.14","major":"1","type":"mediaplayer"}`
- 22 (9 golden lines): `iTunes/10.7 Downcast/5608` → `{"name":"iTunes","version":"10.7","major":"10","type":"mediaplayer"}`; `iTunes/10.5.2 (PodCruncher 2.2)` → `{"name":"iTunes","version":"10.5.2","major":"10","type":"mediaplayer"}`
- 23 (1 golden lines): `com.riseupradioalarm/1.0.3` → `{"name":"riseupradioalarm","version":"1.0.3","major":"1","type":"mediaplayer"}`
- 24 (80 golden lines): `; wv)wmplayer abc` → `{"name":"mplayer","version":"abc","major":"","type":"mediaplayer"}`; `Build/x mplayer/x1` → `{"name":"mplayer","version":"x1","major":"1","type":"mediaplayer"}`
- 26 (13 golden lines): `Build/xflrp/x1flrp_x1` → `{"name":"Flip Player","version":"x1flrp_x1","major":"11","type":"mediaplayer"}`; ` flrp/abc (iPhone; iOS 17.0)` → `{"name":"Flip Player","version":"abc","major":"","type":"mediaplayer"}`
- 27 (799 golden lines): `MPlayer` → `{"name":"MPlayer","type":"mediaplayer"}`; `yourmuze-` → `{"name":"yourmuze","type":"mediaplayer"}`
- 28 (1 golden lines): `Windows/6.1 UPnP/1.0 DLNADOC/1.50 Home Media Server` → `{"name":"Windows","version":"6.1","major":"6","type":"mediaplayer"}`
- 29 (31 golden lines): `HTC_One_S/2.38.111.10` → `{"name":"HTC One S","version":"2.38.111.10","major":"2","type":"mediaplayer"}`; `BUILD/X;HTC_ONE_S/R123;` → `{"name":"HTC ONE S","version":"R123","major":"123","type":"mediaplayer"}`
- 31 (2 golden lines): `BUILD/X; V-2.3.4;RAD.IO 2.3.4` → `{"name":"rad.io","version":"2.3.4","major":"2","type":"mediaplayer"}`; `rad.io 1.18.1 rv:593 (iPhone 4S; iPhone OS 7.0.4; de_DE)` → `{"name":"rad.io","version":"1.18.1","major":"1","type":"mediaplayer"}`
- 32 (1 golden lines): `radio.de 1.9.1 rv:1 (iPhone; iPhone OS 7.0.3; de_DE)` → `{"name":"rad.io","version":"1.9.1","major":"1","type":"mediaplayer"}`

### Vehicles

Key `device`:

| # | Regexes, tried in order | Assignments |
|---|---|---|
| 1 | `/aftlbt962e2/i` | vendor = "BMW" |
| 2 | `/dilink.+(byd) auto/i` | vendor ← $1 |
| 3 | `/aftlft962x3/i` | vendor = "Jeep"; model = "Wagooner" |
| 4 | `/(rivian) (r1t)/i` | vendor ← $1; model ← $2 |

Examples (2.0.11 output for this extension alone; "N golden lines" counts lines decided by that regex):

- 1 (797 golden lines): `aftlbt962e2(` → `{"vendor":"BMW"}`
- 2 (1 golden lines): `Mozilla/5.0 (Linux; Android 10; DiLink BYD Auto) AppleWebKit/537.36 Chrome/91.0 Safari/537.36` → `{"vendor":"BYD"}`
- 3 (694 golden lines): `aftlft962x3: 1` → `{"vendor":"Jeep","model":"Wagooner"}`
- 4 (1 golden lines): `Mozilla/5.0 (X11; Linux) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/110.0 Safari/537.36 Rivian R1T` → `{"vendor":"Rivian","model":"R1T"}`
