# 03: Browser rules

The browser component sets `name`, `version`, `major` (always derived from `version`, 02 §4.1) and `type`.
In 1.0.42 the browser map is `regexes.browser`, which starts at L218. 2.0.11 also sets `type` for some rules. These are `"inapp"` for apps that embed a browser and `"fetcher"` for Lighthouse. The `type` values that extensions set are in 02.

## 1. How to read the table

- Rows are **groups in 2.0.11 order**. Within a row, regexes are tried in the order shown, and the first match decides (02 §3.1).
- `L<n>` or `1.0.42 L<n>` means "the regex on line n of 1.0.42 `src/ua-parser.js`, unchanged". Copy it from there.
- "as in 1.0.42" means the props are also unchanged. Otherwise the assignments are spelled out in the notation of 02 §6.
- Status values:
  - "baseline": the regexes and props are identical to 1.0.42, though the row may have moved;
  - "same regexes, new assignments or grouping";
  - "some regexes new or rewritten";
  - "new or rewritten".
- Patterns that are not cited by line number were written by the spec author to fit the probes (README).
- The rule IDs V2-B<n> used in the notes refer to rows of this table.

Counts: 73 groups, of which 34 are baseline and 39 are changed or new.

## 2. Ordered table

| # | Regexes, tried in order | Assignments (`$n` = capture n) | Status |
|---|---|---|---|
| 1 | 1.0.42 L220 | version ← $1; name = "Mobile Chrome" | same regexes, new assignments or grouping |
| 2 | `/webview.+edge\/([\w\.]+)/i` | version ← $1; name = "Edge WebView"; type = "inapp" | new or rewritten |
| 3 | L222 | as in 1.0.42 | baseline |
| 4 | L226, L227, L228 | as in 1.0.42 | baseline |
| 5 | L230 | as in 1.0.42 | baseline |
| 6 | L232 | as in 1.0.42 | baseline |
| 7 | L234 | as in 1.0.42 | baseline |
| 8 | L238 | as in 1.0.42 | baseline |
| 9 | L240 | as in 1.0.42 | baseline |
| 10 | 1.0.42 L242<br>1.0.42 L243<br>1.0.42 L246<br>1.0.42 L247<br>`/(flock\|rockmelt\|midori\|epiphany\|silk\|skyfire\|ovibrowser\|bolt\|iron\|vivaldi\|iridium\|phantomjs\|bowser\|qupzilla\|falkon\|rekonq\|puffin\|whale(?!.+naver)\|qqbrowserlite\|duckduckgo\|klar\|helio\|(?=comodo_)?dragon)\/v?([-\w\.]+)/i`<br>`/(brave)\/([\d\.]+)/i`<br>1.0.42 L252<br>1.0.42 L253 | name ← $1; version ← $2 | some regexes new or rewritten |
| 11 | `/(atlas\|bertina\|dooble\|hibrowser\|otter\|palemoon\|qutebrowser\|lg browser)\/v?([-\w\.]+)/i`<br>`/(lightpanda)\/([\w\.]+)/i`<br>`/(steam) (?:clien\|gameo\|tenf)/i` | name ← $1; version ← $2 | new or rewritten |
| 12 | `/(brave) chrome\/([\d\.]+)/i` | name ← $1; version ← $2 | new or rewritten |
| 13 | `/(aloha)browser\/([\w\.]+)/i` | name ← $1; version ← $2 | new or rewritten |
| 14 | `/(avira)\/([\w\.]+)/i` | name ← $1 with /(.+)/ → "$1 Secure Browser"; version ← $2 | new or rewritten |
| 15 | `/norton\/([\w\.]+)/i` | version ← $1; name = "Norton Private Browser" | new or rewritten |
| 16 | `/(qwant)browser\/([\d\.]+)/i`<br>`/(qwant)(?:ios\|mobile)\/([\d\.]+)/i` | name ← $1; version ← $2 | new or rewritten |
| 17 | `/ HBPC\/([\w\.]+)/` | version ← $1; name = "Huawei Browser" | new or rewritten |
| 18 | `/(surf)browser\/([\d\.]+)/i` | name ← $1; version ← $2 | new or rewritten |
| 19 | `/ecosia \w+@([\w\.]+)/i` | version ← $1; name = "Ecosia" | new or rewritten |
| 20 | `/ mms\/([\w\.]+)$/i` | version ← $1; name = "Opera Neon" | new or rewritten |
| 21 | L255 | as in 1.0.42 | baseline |
| 22 | L257 | as in 1.0.42 | baseline |
| 23 | `/(?:\buc? ?browser\|(?:juc.+)ucweb\|\bucmobile)[\/ ]?([\w\.]+)/i` | version ← $1; name = "UCBrowser" | new or rewritten |
| 24 | L261, L262, L263 | as in 1.0.42 | baseline |
| 25 | L265 | as in 1.0.42 | baseline |
| 26 | L267 | as in 1.0.42 | baseline |
| 27 | L269 | as in 1.0.42 | baseline |
| 28 | L271 | as in 1.0.42 | baseline |
| 29 | L273 | as in 1.0.42 | baseline |
| 30 | L275 | as in 1.0.42 | baseline |
| 31 | `/ opt\/([\w\.]+)/i` | version ← $1; name = "Opera Touch" | new or rewritten |
| 32 | L279 | as in 1.0.42 | baseline |
| 33 | L281 | as in 1.0.42 | baseline |
| 34 | L283 | as in 1.0.42 | baseline |
| 35 | L285 | as in 1.0.42 | baseline |
| 36 | 1.0.42 L287 | version ← $1; name = "Mobile Firefox" | same regexes, new assignments or grouping |
| 37 | L289 | as in 1.0.42 | baseline |
| 38 | L291 | as in 1.0.42 | baseline |
| 39 | L293 | as in 1.0.42 | baseline |
| 40 | L295 | as in 1.0.42 | baseline |
| 41 | L297 | as in 1.0.42 | baseline |
| 42 | L299 | as in 1.0.42 | baseline |
| 43 | L301, L302, L303 | as in 1.0.42 | baseline |
| 44 | `/(lbbrowser\|rekonq\|luakit)/i` | name ← $1 | new or rewritten |
| 45 | `/version\/([\w\.]+) .+ (brave)$/i` | version ← $1; name ← $2 | new or rewritten |
| 46 | `/chrome-(lighthouse)$/i` | name ← $1; type = "fetcher" | new or rewritten |
| 47 | `/wv\).+chrome\/([\w\.]+).+edgw\//i` | version ← $1; name = "Edge WebView2"; type = "inapp" | new or rewritten |
| 48 | `/bing(?:sapphire\|web)\/([\w\.]+)/i` | version ← $1; name = "Bing"; type = "inapp" | new or rewritten |
| 49 | `/zalo[a-z\/ ]*([-\w\.]+)/i` | version ← $1; name = "Zalo"; type = "inapp" | new or rewritten |
| 50 | 1.0.42 L306 | name ← $1; type = "inapp" | same regexes, new assignments or grouping |
| 51 | 1.0.42 L308<br>`/ome\/([\w\.]+).+(360)[es]e$/i` | version ← $1; name ← $2 | some regexes new or rewritten |
| 52 | 1.0.42 L313 | name = "Facebook"; version ← $2; type = "inapp" | same regexes, new assignments or grouping |
| 53 | `/(Klarna)[\/ ]([\w\.]+)/i`<br>1.0.42 L316<br>1.0.42 L317<br>1.0.42 L318<br>1.0.42 L319<br>1.0.42 L320<br>1.0.42 L321<br>1.0.42 L322<br>`/(instagram\|snapchat)[\/ ]([-\w\.]+)/i` | name ← $1; version ← $2; type = "inapp" | some regexes new or rewritten |
| 54 | `/(chromium)[\/ ]([-\w\.]+)/i` | name ← $1; version ← $2 | new or rewritten |
| 55 | 1.0.42 L325 | version ← $1; name = "GSA"; type = "inapp" | same regexes, new assignments or grouping |
| 56 | `/(?:musical_ly\|trill)(?:.+app_?version\/\|_)([\w\.]+)/i` | version ← $1; name = "TikTok"; type = "inapp" | new or rewritten |
| 57 | L330 | as in 1.0.42 | baseline |
| 58 | 1.0.42 L333 | name = "Chrome WebView"; version ← $2; type = "inapp" | same regexes, new assignments or grouping |
| 59 | L336 | as in 1.0.42 | baseline |
| 60 | `/chrome\/([\w\.]+) mobile/i` | version ← $1; name = "Mobile Chrome" | new or rewritten |
| 61 | L339 | as in 1.0.42 | baseline |
| 62 | `/version\/([\w\.\,]+) .*mobile(?:\/\w+ \| ?)safari/i` | version ← $1; name = "Mobile Safari" | new or rewritten |
| 63 | `/iphone .*mobile(?:\/\w+ \| ?)safari/i` | name = "Mobile Safari" | new or rewritten |
| 64 | `/version\/([\w\.\,]+) .*(safari)/i` | version ← $1; name ← $2 | new or rewritten |
| 65 | 1.0.42 L346 | name ← $1; version = "1" | same regexes, new assignments or grouping |
| 66 | L349 | as in 1.0.42 | baseline |
| 67 | `/^(chatgpt)[\/ ]([\w\.]+)/i` | name ← $1; version ← $2; type = "inapp" | new or rewritten |
| 68 | `/(?:mobile\|tablet);.*(firefox)\/([\w\.-]+)/i` | name = "Mobile Firefox"; version ← $2 | new or rewritten |
| 69 | L353 | as in 1.0.42 | baseline |
| 70 | L355 | as in 1.0.42 | baseline |
| 71 | L357 | as in 1.0.42 | baseline |
| 72 | 1.0.42 L359<br>1.0.42 L360<br>1.0.42 L361<br>1.0.42 L363<br>1.0.42 L365<br>1.0.42 L366<br>`/(mozilla)\/([0-4][\w\.]+)(?!.+compatible)/i`<br>1.0.42 L369<br>1.0.42 L371 | name ← $1; version ← $2 with /_/g → "." | some regexes new or rewritten |
| 73 | 1.0.42 L374 | name ← $1; version ← $2 with /[^\d\.]+./ → "" | same regexes, new assignments or grouping |

## 3. What happened to the 1.0.42 rules that are not reused verbatim

"not present verbatim" means 2.0.11 does not behave as if that exact regex were in the list. Its job is done by a rewritten row, or it is gone.

| 1.0.42 lines | Fate in 2.0.11 |
|---|---|
| L220 | L220 → rule #1 |
| L242, L243, L246, L247, L250, L252, L253 | L242 → rule #10, L243 → rule #10, L246 → rule #10, L247 → rule #10, L250 → not present verbatim, L252 → rule #10, L253 → rule #10 |
| L259 | L259 → not present verbatim |
| L277 | L277 → not present verbatim |
| L287 | L287 → rule #36 |
| L305, L306 | L305 → not present verbatim, L306 → rule #50 |
| L308, L309 | L308 → rule #51, L309 → not present verbatim |
| L313 | L313 → rule #52 |
| L315, L316, L317, L318, L319, L320, L321, L322, L323 | L315 → not present verbatim, L316 → rule #53, L317 → rule #53, L318 → rule #53, L319 → rule #53, L320 → rule #53, L321 → rule #53, L322 → rule #53, L323 → not present verbatim |
| L325 | L325 → rule #55 |
| L327 | L327 → not present verbatim |
| L333 | L333 → rule #58 |
| L342 | L342 → not present verbatim |
| L344 | L344 → not present verbatim |
| L346 | L346 → rule #65 |
| L359, L360, L361, L363, L365, L366, L369, L371 | L359 → rule #72, L360 → rule #72, L361 → rule #72, L363 → rule #72, L365 → rule #72, L366 → rule #72, L369 → rule #72, L371 → rule #72 |
| L374 | L374 → rule #73 |

## 4. Catalogue notes

### Notes on individual rules

These facts were all observed in 2.0.11. Each line shows an input, then the output, then what it pins down.

- **Rule 10, the 1.0.42 L250 group.** An optional `v` is allowed between `/` and the version for every name in the alternation. `brave` is not one of them: it has its own regex, which needs digits.
  - `vivaldi/v1` gives `vivaldi` with version `"1"`.
  - `epiphany/v2.3.4` gives version `"2.3.4"`.
  - `brave/v3` gives `{}`. `brave/1a` gives version `"1"`.
  - Firefox, Opera and Konqueror do not drop the `v`. Their rules are baseline.
- **Brave.**
  - `Brave Chrome/<digits and dots>` takes the name from the UA, keeping its case.
  - `Version/<v> <anything> brave` is recognised only when `brave` is the last word of the UA, preceded by a space, and at least one other character sits between the version and that space. This is rule 45.
  - `Version/1.2 x brave` gives `brave` 1.2.
  - `Version/1.2 brave`, `Version/1.2 x brave y` and `Version/1.2 (brave)` give `{}`.
- **Huawei Browser (rule 17).** The token is case-sensitive `HBPC/` and must be preceded by a space.
  - `x HBPC/1.2a` gives version `"1.2a"`.
  - `x hbpc/11.0` and `xhbpc/1` give `{}`.
- **Names that keep the UA's case.** Aloha (`(aloha)browser/`), Qwant (`qwantbrowser/`, `qwantios/`, `qwantmobile/`), Surf (`surfbrowser/` + digits) and Avira all take the name from the UA.
  - `QwantBrowser/1` gives `Qwant`. `qwantmobile/1` gives `qwant`.
  - `qwantbrowser/` is tried before `qwantmobile/` anywhere in the UA.
- **Secure browsers.** `avast/`, `AVG/` and `avira/` give the name as typed, followed by ` Secure Browser`.
  - `avast/1` gives `avast Secure Browser`. `Avira/1` gives `Avira Secure Browser`.
  - `norton/` always gives `Norton Private Browser`.
- **UC Browser.** `ucmobile` must start at a word boundary.
- **Opera Touch (rule 31).** `opt/` must be preceded by a space.
  - `x OPT/2.9` gives Opera Touch. `(OPT/2.9` and `opt/1.2` give `{}`.
- **Rule 44.** `lbbrowser`, `rekonq` and `luakit` are name-only alternatives of one regex, so the leftmost of them in the UA wins.
  - `rekonq, luakit` gives `rekonq`. `luakit rekonq` gives `luakit`.
  - Rule 44 comes after MIUI, Smart Lenovo Browser and the other rules above it: `luakit miuibrowser/1` gives `MIUI Browser`.
  - It comes before rules 45 to 49, which are the Brave tail, Lighthouse, Edge WebView2, Bing and Zalo.
- **Klarna.** The separator may be `/` or a space. `MSIE(Klarna 1.0` gives `Klarna`.
- **Cobalt (rule 73).** The version is the captured token with its first run of characters other than digits and `.` deleted, together with the one character that follows that run.
  - `25.lts.1` gives `25.1`. `25.lts` gives `25.`. `1x2` gives `1`. `x1` gives `""` (the key is present). `.5` gives `.5`.
- **Mobile Chrome (rule 60).** `chrome/<v> mobile` gives `Mobile Chrome`. Ablation shows that this one rule decides 2,722 golden lines.
- **Old Safari (rule 65).** The 1.0.42 L346 regex now fixes the version to `"1"`.
- **Mozilla (rule 72).** `mozilla/<0-4>...` without a later `compatible` gives `mozilla` and its version.

## 5. Agreement

Field agreement with 2.0.11 on `golden/core.jsonl.gz`. "corpus" is the 32,614 real-world, documentation and MIT-test UAs. "probe" is the 8,002 UAs the author wrote in the second probing round (`src` = `probe:<topic>`). "fuzz" is the 18,000 token-fuzz UAs (`src` = `fuzz:<seed>`). The number in brackets is the count of differing lines.

| field | set | alpha.3 (MIT) | 1.0.42 (baseline) | this specification (lab model) |
|---|---|---|---|---|
| browser.name | corpus | 97.27% (890) | 90.88% (2975) | 100.00% (0) |
| browser.name | probe | 99.91% (7) | 13.20% (6946) | 100.00% (0) |
| browser.name | fuzz | 95.92% (735) | 94.75% (945) | 99.98% (4) |
| browser.version | corpus | 97.80% (719) | 97.16% (926) | 100.00% (0) |
| browser.version | probe | 99.91% (7) | 99.90% (8) | 100.00% (0) |
| browser.version | fuzz | 96.13% (696) | 96.64% (605) | 99.98% (4) |
| browser.major | corpus | 97.87% (696) | 97.81% (713) | 100.00% (0) |
| browser.major | probe | 99.91% (7) | 99.90% (8) | 100.00% (0) |
| browser.major | fuzz | 96.69% (596) | 97.32% (482) | 99.98% (4) |
| browser.type | corpus | 98.92% (352) | 98.92% (352) | 100.00% (0) |
| browser.type | probe | 99.90% (8) | 99.90% (8) | 100.00% (0) |
| browser.type | fuzz | 99.09% (163) | 99.09% (163) | 100.00% (0) |

### Which changes close which gaps

Each line below is one change of the lab model relative to 1.0.42, which is one hunk of a zero-context diff. The count is the largest number of golden core lines (all 58,616) on which one field of this component becomes wrong when only that change is reverted. The fields that break are listed. Only the fields of this component are counted: the components are independent, so a break elsewhere would be an artefact of reverting a hunk out of context. The counts exclude the lines that the lab model already gets wrong (README, Agreement).

Changes with a count of 0 were motivated by probes and fuzz lines rather than by the corpus. They are kept because 2.0.11 behaves that way.

| lines broken | regex added by the change (or removed, if marked) | fields broken |
|---|---|---|
| 9867 | `/chrome\/([\w\.]+) mobile/i` | browser.name 9867 |
| 743 | `(removed) (assignment or grouping change) ], [NAME, [VERSION, strMapper, oldSafariMap]], [` | browser.version 743, browser.major 493 |
| 480 | `/(mozilla)\/([0-4][\w\.]+)(?!.+compatible)/i,` | browser.name 480, browser.version 480, browser.major 480 |
| 182 | `/(atlas\|bertina\|dooble\|hibrowser\|otter\|palemoon\|qutebrowser\|lg browser)\/v?([-\w\.]+)/i,` | browser.name 182, browser.version 172, browser.major 154 |
| 180 | `/(Klarna)[\/ ]([\w\.]+)/i,` | browser.type 180, browser.name 2, browser.version 2, browser.major 2 |
| 129 | `/(instagram\|snapchat)[\/ ]([-\w\.]+)/i` | browser.type 129 |
| 119 | `(removed) (assignment or grouping change) ], [[NAME, CHROME+' WebView'], VERSION], [` | browser.type 119 |
| 84 | `/webview.+edge\/([\w\.]+)/i` | browser.name 84, browser.type 2 |
| 82 | `/version\/([\w\.\,]+) .*mobile(?:\/\w+ \| ?)safari/i` | browser.name 82 |
| 69 | `/(flock\|rockmelt\|midori\|epiphany\|silk\|skyfire\|ovibrowser\|bolt\|iron\|vivaldi\|iridium\|phantomjs\|bowse` | browser.version 69, browser.name 2, browser.major 2 |
| 62 | `/(?:musical_ly\|trill)(?:.+app_?version\/\|_)([\w\.]+)/i` | browser.type 62, browser.name 7, browser.version 7, browser.major 7 |
| 43 | `/(?:mobile\|tablet);.*(firefox)\/([\w\.-]+)/i` | browser.name 43 |
| 36 | `/version\/([\w\.]+) .+ (brave)$/i` | browser.name 36, browser.version 27, browser.major 26, browser.type 18 |
| 27 | `/(lbbrowser\|rekonq\|luakit)/i` | browser.name 27, browser.version 6, browser.major 6, browser.type 1 |
| 18 | `/(?:\buc? ?browser\|(?:juc.+)ucweb\|\bucmobile)[\/ ]?([\w\.]+)/i` | browser.name 18, browser.version 17, browser.major 17 |
| 18 | `(removed) (assignment or grouping change) ], [VERSION, [NAME, FIREFOX]], [` | browser.name 18 |
| 11 | `/iphone .*mobile(?:\/\w+ \| ?)safari/i` | browser.name 11, browser.version 11, browser.major 11 |
| 9 | `(removed) (assignment or grouping change) ], [NAME, [VERSION, /master.\|lts./, ""]]` | browser.version 9, browser.major 9 |
| 3 | `/^(chatgpt)[\/ ]([\w\.]+)/i` | browser.name 3, browser.version 3, browser.major 3, browser.type 3 |
| 1 | `/ome\/([\w\.]+).+(360)[es]e$/i` | browser.name 1 |

1 further changes in this component break no golden line when reverted alone.

## 6. Examples

For each changed or new row, up to three golden lines whose decisive match is that row (corpus lines first), with 2.0.11's output for this component.

**browser #1** (82 corpus UAs decided here)

- `Mozilla/5.0 (Macintosh; Intel Mac OS X 10_13_5) AppleWebKit/605.1.15 (KHTML, like Gecko) CriOS/102 Version/11.1.1 Safari/605.1.15` → `{"name":"Mobile Chrome","version":"102","major":"102"}`
- `Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) CriOS/159 Version/11.1.1 Safari/605.1.15` → `{"name":"Mobile Chrome","version":"159","major":"159"}`
- `Mozilla/5.0 (iPhone; CPU iPhone OS 18_6 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) CriOS/140.0 Mobile/15E148 Safari/604.1` → `{"name":"Mobile Chrome","version":"140.0","major":"140"}`

**browser #2** (2 corpus UAs decided here)

- `Mozilla/5.0 (Windows IoT 10.0; Android 6.0.1; WebView/3.0) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/64.0.3282.140 Mobile Safari/537.36 Edge/18.17763` → `{"name":"Edge WebView","version":"18.17763","major":"18","type":"inapp"}`
- `Mozilla/5.0 (Windows NT 10.0; Win64; x64; Xbox; Xbox One; WebView/3.0) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/70.0.3538.102 Safari/537.36 Edge/18.19041` → `{"name":"Edge WebView","version":"18.19041","major":"18","type":"inapp"}`

**browser #10** (10014 corpus UAs decided here)

- `MSIE 6` → `{"name":"IE","version":"6","major":"6"}`
- `MSIE 5.0` → `{"name":"IE","version":"5.0","major":"5"}`
- `MSIE 5.5` → `{"name":"IE","version":"5.5","major":"5"}`

**browser #11** (154 corpus UAs decided here)

- `Mozilla/5.0 (X11; Linux x86_64; rv:3.0) Goanna/20170207 PaleMoon/27.1.0` → `{"name":"PaleMoon","version":"27.1.0","major":"27"}`
- `(Windows NT 6.2; WOW64) KHTML/4.11 Gecko/20130308 Firefox/23.0 (PaleMoon/20.3)` → `{"name":"PaleMoon","version":"20.3","major":"20"}`
- `Mozilla/5.0 (Windows NT 5.1; rv:2.0) Gecko/20110407 Firefox/4.0.3 PaleMoon/4.0.3` → `{"name":"PaleMoon","version":"4.0.3","major":"4"}`

**browser #12** (2 corpus UAs decided here)

- `Mozilla/5.0 (Linux; Android 11; SM-T870) AppleWebKit/537.36 (KHTML, like Gecko) Brave Chrome/88.0.4324.96 Safari/537.36` → `{"name":"Brave","version":"88.0.4324.96","major":"88"}`
- `Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_3) AppleWebKit/537.36 (KHTML, like Gecko) Brave Chrome/80.0.3987.87 Safari/537.36` → `{"name":"Brave","version":"80.0.3987.87","major":"80"}`

**browser #13** (6 corpus UAs decided here)

- `Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/117.0.0.0 Mobile Safari/537.36 AlohaBrowser/5.6.1` → `{"name":"Aloha","version":"5.6.1","major":"5"}`
- `Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/98.0.4758.102 AlohaBrowser/1.3.0.0 Safari/537.36` → `{"name":"Aloha","version":"1.3.0.0","major":"1"}`
- `Mozilla/5.0 (iPad; CPU iPhone OS 19_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148 Version/19.0 Safari/605.1.15 AlohaBrowser/7.5.1` → `{"name":"Aloha","version":"7.5.1","major":"7"}`

**browser #14** (7 corpus UAs decided here)

- `Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Avira/131.0.0.0` → `{"name":"Avira Secure Browser","version":"131.0.0.0","major":"131"}`
- `Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/129.0.0.0 Safari/537.36 Avira/129.0.0.0` → `{"name":"Avira Secure Browser","version":"129.0.0.0","major":"129"}`
- `avira/v) (0125/x1` → `{"name":"avira Secure Browser","version":"v","major":""}`

**browser #15** (5 corpus UAs decided here)

- `Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Norton/131.0.0.0` → `{"name":"Norton Private Browser","version":"131.0.0.0","major":"131"}`
- `Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36 Norton/158.0.0.0` → `{"name":"Norton Private Browser","version":"158.0.0.0","major":"158"}`
- `Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36 Norton/130.0.0.0` → `{"name":"Norton Private Browser","version":"130.0.0.0","major":"130"}`

**browser #16** (3 corpus UAs decided here)

- `QwantMobile/2.0 (Android 8.0.0; Mobile; rv:59.0) Gecko/59.0 Firefox/59.0 QwantBrowser/59.0` → `{"name":"Qwant","version":"59.0","major":"59"}`
- `QwantMobile/2.0 (iPad; CPU OS 15_8_3 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) QwantiOS/2.7.0b1 Mobile/15E148 Safari/605.1.15` → `{"name":"Qwant","version":"2.0","major":"2"}`
- `Mozilla/5.0 (iPhone; CPU iPhone OS 16_1_2 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) QwantMobile/6.7.6 Mobile/15E148 Safari/605.1.15` → `{"name":"Qwant","version":"6.7.6","major":"6"}`

**browser #17** (2 corpus UAs decided here)

- `Mozilla/5.0 (Windows NT 6.1; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/85.0.4183.121 Safari/537.36 HBPC/11.0.2.302` → `{"name":"Huawei Browser","version":"11.0.2.302","major":"11"}`
- `Mozilla/5.0 (Linux; Android 4.0.3; TAB-PROTAB26 Build/IML74K) AppleWebKit/535.19 (KHTML, li;  HBPC/_10.0)ke Gecko) Chrome/18.0.1025.166 Safari/535.19` → `{"name":"Huawei Browser","version":"_10.0","major":"10"}`

**browser #18** (1 corpus UAs decided here)

- `Mozilla/5.0 (Android 6.0; HUAWEI ALE-L21) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/30.0.0.0 Mobile Safari/537.36 SurfBrowser/3.0` → `{"name":"Surf","version":"3.0","major":"3"}`

**browser #19** (6 corpus UAs decided here)

- `Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/119.0.0.0 Mobile Safari/537.36 (Ecosia android@119)` → `{"name":"Ecosia","version":"119","major":"119"}`
- `Mozilla/5.0 (iPhone; CPU iPhone OS 10_3_3 like Mac OS X) AppleWebKit/603.3.8 (KHTML, like Gecko) Mobile/14G60 (Ecosia ios@3.0.1.533)` → `{"name":"Ecosia","version":"3.0.1.533","major":"3"}`
- `Mozilla/5.0 (iPhone; CPU iPhone OS 16_2 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148 Safari/605.1.15 (Ecosia ios@8.1.3.72)` → `{"name":"Ecosia","version":"8.1.3.72","major":"8"}`

**browser #20** (2 corpus UAs decided here)

- `Mozilla/5.0 (Macintosh; Intel Mac OS X 10_12_2) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/53.0.2785.21 Safari/537.36 MMS/1.0.2459.0` → `{"name":"Opera Neon","version":"1.0.2459.0","major":"1"}`
- `Mozilla/5.0 (Macintosh; Intel Mac OS X 10_13_1) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/53.0.2785.21 Safari/537.36 MMS/1.0.2531.0` → `{"name":"Opera Neon","version":"1.0.2531.0","major":"1"}`

**browser #23** (1005 corpus UAs decided here)

- `NOKIA6120c/UC Browser7.4.0.65/28/352` → `{"name":"UCBrowser","version":"7.4.0.65","major":"7"}`
- `Nokia5530-C6/UC Browser7.2.2.51/50/352` → `{"name":"UCBrowser","version":"7.2.2.51","major":"7"}`
- `htc star trek/UC Browser7.9.0.102/70/352` → `{"name":"UCBrowser","version":"7.9.0.102","major":"7"}`

**browser #31** (11 corpus UAs decided here)

- `Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/114.0.5735.196 Safari/537.36 OPT/2.9` → `{"name":"Opera Touch","version":"2.9","major":"2"}`
- `Mozilla/5.0 (iPhone; CPU iPhone OS 18_7 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/27.2 Mobile/15E148 Safari/604.1 OPT/6.8.2` → `{"name":"Opera Touch","version":"6.8.2","major":"6"}`
- `Mozilla/5.0 (iPhone; CPU iPhone OS 18_7 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/27.2 Mobile/15E148 Safari/604.1 OPT/6.8.4` → `{"name":"Opera Touch","version":"6.8.4","major":"6"}`

**browser #36** (18 corpus UAs decided here)

- `Mozilla/5.0 (iPad; CPU iPhone OS 8_3 like Mac OS X) AppleWebKit/600.1.4 (KHTML, like Gecko) FxiOS/1.0 Mobile/12F69 Safari/600.1.4` → `{"name":"Mobile Firefox","version":"1.0","major":"1"}`
- `Mozilla/5.0 (iPhone; CPU iPhone OS 18_7 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) FxiOS/162.0 Mobile/15E148 Safari/604.1` → `{"name":"Mobile Firefox","version":"162.0","major":"162"}`
- `Mozilla/5.0 (iPhone; CPU iPhone OS 18_7 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) FxiOS/148.3 Mobile/15E148 Safari/604.1` → `{"name":"Mobile Firefox","version":"148.3","major":"148"}`

**browser #44** (86 corpus UAs decided here)

- `Mozilla/5.0 (Linux x86_64) AppleWebKit/534.26+ WebKitGTK+/1.4.1 luakit/f3a2dbe` → `{"name":"luakit"}`
- `Mozilla/5.0 (X11; U; BSD Four; en-US) AppleWebKit/533.3 (KHTML, like Gecko) rekonq Safari/533.3` → `{"name":"rekonq"}`
- `Mozilla/5.0 (Windows NT 10.0; WOW64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/42.0.2311.154 Safari/537.36 LBBROWSER` → `{"name":"LBBROWSER"}`

**browser #45** (8 corpus UAs decided here)

- `Mozilla/5.0 (iPad; CPU OS 18_7 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/27.2.1 Mobile/15E148 Safari/604.1 Brave` → `{"name":"Brave","version":"27.2.1","major":"27"}`
- `Mozilla/5.0 (iPhone; CPU iPhone OS 18_7 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.6.2 Mobile/15E148 Safari/604.1 Brave` → `{"name":"Brave","version":"26.6.2","major":"26"}`
- `Mozilla/5.0 (iPhone; CPU iPhone OS 18_7 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.6.1 Mobile/15E148 Safari/604.1 Brave` → `{"name":"Brave","version":"26.6.1","major":"26"}`

**browser #46** (1 corpus UAs decided here)

- `Mozilla/5.0 (Linux; Android 7.0; Moto G (4)) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/94.0.4590.2 Mobile Safari/537.36 Chrome-Lighthouse` → `{"name":"Lighthouse","type":"fetcher"}`

**browser #47** (1 corpus UAs decided here)

- `Mozilla/5.0 (Linux; Android 11; SM-G991B Build/RP1A.200720.012; wv) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/91.0.4472.120 Mobile Safari/537.36 EdgW/1.0` → `{"name":"Edge WebView2","version":"91.0.4472.120","major":"91","type":"inapp"}`

**browser #48** (4 corpus UAs decided here)

- `Mozilla/5.0 (iPhone; CPU iPhone OS 27_3 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/27.3 Mobile/15E148 Safari/605.1.15 BingSapphire/34.7.441214001` → `{"name":"Bing","version":"34.7.441214001","major":"34","type":"inapp"}`
- `Mozilla/5.0 (iPhone; CPU iPhone OS 18_5 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.5 Mobile/15E148 Safari/605.1.15 BingSapphire/31.8.430522001` → `{"name":"Bing","version":"31.8.430522001","major":"31","type":"inapp"}`
- `Mozilla/5.0 (Linux; Android 9; MIX 2 Build/PKQ1.190118.001; wv) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/100.0.4893.0 Mobile Safari/537.36 BingWeb/6.9.12` → `{"name":"Bing","version":"6.9.12","major":"6","type":"inapp"}`

**browser #49** (23 corpus UAs decided here)

- `Mozilla/5.0 (iPhone; CPU iPhone OS 13_5_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Zalo/20.05.01 Mobile/15E148` → `{"name":"Zalo","version":"20.05.01","major":"20","type":"inapp"}`
- `Mozilla/5.0 (Linux; Android 5.1; A1601 Build/LMY47I; wv) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/75.0.3770.101 Mobile Safari/537.36 Zalo/1.0` → `{"name":"Zalo","version":"1.0","major":"1","type":"inapp"}`
- `zalo/1) (slider ;6.1` → `{"name":"Zalo","version":"1","major":"1","type":"inapp"}`

**browser #50** (1 corpus UAs decided here)

- `Mozilla/5.0 (iPhone; CPU iPhone OS 15_4_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148 [LinkedInApp]` → `{"name":"LinkedIn","type":"inapp"}`

**browser #51** (5 corpus UAs decided here)

- `Mozilla/5.0 (Windows NT 6.1; WOW64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/52.0.2750.0 Iron Safari/537.36` → `{"name":"Iron","version":"52.0.2750.0","major":"52"}`
- `Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/129.0.0.0 Iron Safari/537.36` → `{"name":"Iron","version":"129.0.0.0","major":"129"}`
- `Mozilla/5.0 (Windows NT 10.0; WOW64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/86.0.4240.198 Safari/537.36 QIHU 360SE` → `{"name":"360","version":"86.0.4240.198","major":"86"}`

**browser #52** (178 corpus UAs decided here)

- `[FBAN/PAAA;FBAV/1.7;FBDM/{density=2.0,width=720,height=1280};FBLC/es_ES;FB_FW/2;FBSN/Android;FBCR/FONIC;FBDV/GT-I9300;FBSV/4.1.2;]` → `{"name":"Facebook","version":"1.7","major":"1","type":"inapp"}`
- `[FBAN/PAAA;FBAV/1.9;FBDM/{density=2.0,width=720,height=1280};FBLC/de_DE;FB_FW/2;FBSN/Android;FBCR/o2 - de;FBDV/GT-I9300;FBSV/4.3;]` → `{"name":"Facebook","version":"1.9","major":"1","type":"inapp"}`
- `[FBAN/FB4A-AZ;FBAV/2.1;FBDM/{density=3.0,width=1080,height=1920};FBLC/de_DE;FBCR/;FBPN/com.facebook.katana;FBDV/HTC One max;FBSV/4.3;]` → `{"name":"Facebook","version":"2.1","major":"2","type":"inapp"}`

**browser #53** (129 corpus UAs decided here)

- `KAKAOSTORY/2.1.5_66 Android/2.3.6 LG-F120K` → `{"name":"KAKAOSTORY","version":"2.1.5_66","major":"2","type":"inapp"}`
- `Instagram/300 CFNetwork/1410.0.3 Darwin/22.6.0` → `{"name":"Instagram","version":"300","major":"300","type":"inapp"}`
- `Snapchat/10.29.1.0 (iPhone10,1; iOS 11.2; gzip)` → `{"name":"Snapchat","version":"10.29.1.0","major":"10","type":"inapp"}`

**browser #54** (21 corpus UAs decided here)

- `Mozilla/5.0 (Linux; Ubuntu 16.04 like Android 4.4) AppleWebKit/537.36 Chromium/65.0.3325.151 Mobile Safari/537.36` → `{"name":"Chromium","version":"65.0.3325.151","major":"65"}`
- `Mozilla/5.0 (Windows NT 10.0; Win64; x64; Chromium GOST) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/119.0.0.0 Safari/537.36` → `{"name":"Chromium","version":"GOST","major":""}`
- `Mozilla/5.0 (X11; Linux i686) AppleWebKit/535.7 (KHTML, like Gecko) Ubuntu/11.10 Chromium/16.0.912.21 Chrome/16.0.912.21 Safari/535.7` → `{"name":"Chromium","version":"16.0.912.21","major":"16"}`

**browser #55** (47 corpus UAs decided here)

- `Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) GSA/300.0 Mobile/15E148 Safari/604.1` → `{"name":"GSA","version":"300.0","major":"300","type":"inapp"}`
- `Mozilla/5.0 (iPad; CPU OS 27_0_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) GSA/451.3.1037362368 Mobile/15E148 Safari/604.1` → `{"name":"GSA","version":"451.3.1037362368","major":"451","type":"inapp"}`
- `Mozilla/5.0 (iPhone; CPU iPhone OS 7_1_2 like Mac OS X) AppleWebKit/537.51.2 (KHTML, like Gecko) GSA/4.2.2.38484 Mobile/11D257 Safari/9537.53` → `{"name":"GSA","version":"4.2.2.38484","major":"4","type":"inapp"}`

**browser #56** (15 corpus UAs decided here)

- `Mozilla/5.0 (iPhone; CPU iPhone OS 18_6_2 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148 Safari/604.1 trill_43.0.0 BytedanceWebview/d8a21c6` → `{"name":"TikTok","version":"43.0.0","major":"43","type":"inapp"}`
- `web0s;./5.0musical_ly_1_2` → `{"name":"TikTok","version":"1_2","major":"12","type":"inapp"}`
- `arkweb(11 kx(x1 kb-1_2 trill_1` → `{"name":"TikTok","version":"1","major":"1","type":"inapp"}`

**browser #58** (119 corpus UAs decided here)

- `Mozilla/5.0 (Linux; Android 12; Retroid Pocket 2s; wv) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"name":"Chrome WebView","version":"120.0.0.0","major":"120","type":"inapp"}`
- `Mozilla/5.0 (Linux; Android 9; KFMAWI Build/PS7312; wv) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/70.0.3538.110 Safari/537.36` → `{"name":"Chrome WebView","version":"70.0.3538.110","major":"70","type":"inapp"}`
- `Mozilla/5.0 (Linux; Android 7.0; Pixel C Build/NRD90M; wv) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/52.0.2743.98 Safari/537.36` → `{"name":"Chrome WebView","version":"52.0.2743.98","major":"52","type":"inapp"}`

**browser #60** (9867 corpus UAs decided here)

- `Mozilla/5.0 (Linux; 13; TB310XU) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Mobile Safari/537.36` → `{"name":"Mobile Chrome","version":"124.0.0.0","major":"124"}`
- `Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/159.0.0.0 Mobile Safari/537.36` → `{"name":"Mobile Chrome","version":"159.0.0.0","major":"159"}`
- `Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Mobile Safari/537.36` → `{"name":"Mobile Chrome","version":"158.0.0.0","major":"158"}`

**browser #62** (164 corpus UAs decided here)

- `Mozilla/5.0 (BB10; Touch) /537.10+ (KHTML, like Gecko) Version/10.0.9.2372 Mobile Safari/537.10+` → `{"name":"Mobile Safari","version":"10.0.9.2372","major":"10"}`
- `Mozilla/5.0 (BB10; Kbd) AppleWebKit/537.10 (KHTML, like Gecko) Version/10.1.0.1471 Mobile Safari/537.10` → `{"name":"Mobile Safari","version":"10.1.0.1471","major":"10"}`
- `Mozilla/5.0 (BB10; Touch) AppleWebKit/537.3+ (KHTML, like Gecko) Version/10.0.9.388 Mobile Safari/537.3+` → `{"name":"Mobile Safari","version":"10.0.9.388","major":"10"}`

**browser #63** (10 corpus UAs decided here)

- `Mozilla/5.0 (iPhone; CPU iPhone OS 16_3 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko)  Mobile/15E148 Safari/604.1` → `{"name":"Mobile Safari"}`

**browser #64** (101 corpus UAs decided here)

- `Mozilla/5.0 (Linux; U; en-US) AppleWebKit/532.2 Version/1.0 Safari/532.2 Pixi/1.1` → `{"name":"Safari","version":"1.0","major":"1"}`
- `Mozilla/5.0 (Windows NT 6.1; WOW64) AppleWebKit/534+ (KHTML, like Gecko) Version/5.1.1 Safari/534.51.22` → `{"name":"Safari","version":"5.1.1","major":"5"}`
- `Mozilla/5.0 (MorphOS; PowerPC 3_15) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/14.0 Safari/605.1.15` → `{"name":"Safari","version":"14.0","major":"14"}`

**browser #65** (743 corpus UAs decided here)

- `Mozilla/5.0 (NokiaE71)UC AppleWebkit(like Gecko) Safari/530` → `{"name":"Safari","version":"1","major":"1"}`
- `Mozilla/5.0 (Macintosh; U; PPC Mac OS X; en) AppleWebKit/103u (KHTML, like Gecko) safari/100` → `{"name":"safari","version":"1","major":"1"}`
- `CocoonJS/1.4 (android 4.0.3; LG-P880 AppleWebKit/999.00 (KHTML, like Gecko) Mobile Safari/9999.00.0` → `{"name":"Mobile Safari","version":"1","major":"1"}`

**browser #67** (2 corpus UAs decided here)

- `ChatGPT/1.2024.348 (iOS 16.7.12; iPhone10,5; build 12643679358)` → `{"name":"ChatGPT","version":"1.2024.348","major":"1","type":"inapp"}`
- `chatgpt/vx1) (kv 120.0.0.0) (sunos 17_0) (story; 17_0` → `{"name":"chatgpt","version":"vx1","major":"1","type":"inapp"}`

**browser #68** (43 corpus UAs decided here)

- `Mozilla/5.0 (Mobile; rv:15.0) Gecko/15.0 Firefox/15.0` → `{"name":"Mobile Firefox","version":"15.0","major":"15"}`
- `Mozilla/5.0 (Tablet; rv:29.0) Gecko/29.0 Firefox/29.0` → `{"name":"Mobile Firefox","version":"29.0","major":"29"}`
- `Mozilla/5.0 (Mobile; rv:26.0) Gecko/18.0 Firefox/26.0` → `{"name":"Mobile Firefox","version":"26.0","major":"26"}`

**browser #72** (7280 corpus UAs decided here)

- `w3m/0.3` → `{"name":"w3m","version":"0.3","major":"0"}`
- `w3m/0.4` → `{"name":"w3m","version":"0.4","major":"0"}`
- `w3m/0.5` → `{"name":"w3m","version":"0.5","major":"0"}`

**browser #73** (15 corpus UAs decided here)

- `Mozilla/5.0 (X11; Linux x86_64) Cobalt/9.0-qa (unlike Gecko) Starboard/4` → `{"name":"Cobalt","version":"9.0","major":"9"}`
- `Mozilla/5.0 (X11; Linux x86_64) Cobalt/11.0-qa (unlike Gecko) Starboard/6` → `{"name":"Cobalt","version":"11.0","major":"11"}`
- `Mozilla/5.0 (X11; Linux x86_64) Cobalt/23.lts.1.0-qa (unlike Gecko) v8/8.8.278.8-jit gles Starboard/15` → `{"name":"Cobalt","version":"23.1.0","major":"23"}`


## Not determined

- `( opt/_5.0)` gives `{}`, but `x opt/_5.0` and `( opt/1` both give Opera Touch. Some earlier rule that sets no browser field must win in that one context. The author did not find which. The golden fuzz lines that show it are listed in README.md, under the residual core fuzz UAs.
- The relative order of rules 45 to 49 against rules 50 to 73 was fixed only where the corpus or a probe forced it.
