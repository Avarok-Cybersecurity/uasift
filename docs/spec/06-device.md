# 06: Device rules

The device component sets `type`, `vendor` and `model`. In 1.0.42 the device map is `regexes.device` (L408).

Helpers used in the table:

- `trim(s)`: remove leading whitespace (1.0.42 `trim` without a length).
- `hbbtvVendor(v)`: `trim(v)`, then delete everything up to and including the last `/` that is followed by a word character.

Several groups moved. **The table order is authoritative**, and a "baseline" row may sit at a different position than in 1.0.42. Moved blocks, all pinned by probes:

- **Lenovo** tablets, then Lenovo phones, now come right after Realme and before Motorola. Lenovo phones therefore beat LG, Nokia, Google, Amazon, HTC and Motorola, but lose to Samsung, Huawei, Xiaomi, OnePlus, OPPO, Vivo/BLU and Realme.
- The **OnePlus** `a\d0\d\d` regex joined the OnePlus model-code group, which comes before OPPO.
- **Consoles** now come before three wearables (Moto 360, SmartWatch 3, G Watch R). Those come before the Zebra wearable and the XR rules (Pico, Glass, Quest, mobile VR), and all of these come before the unidentified smart TV rules. The other wearables, such as Pebble, follow the smart TV rules.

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
- The rule IDs V2-D<n> used in the notes refer to rows of this table.

Counts: 119 groups, of which 69 are baseline and 50 are changed or new.

## 2. Ordered table

| # | Regexes, tried in order | Assignments (`$n` = capture n) | Status |
|---|---|---|---|
| 1 | L415 | as in 1.0.42 | baseline |
| 2 | L417, L418, L419 | as in 1.0.42 | baseline |
| 3 | `/(?:\/\|\()(ip(?:hone\|od)[\w, ]*)(?:\/\|;\|\))/i` | model ← $1; vendor = "Apple"; type = "mobile" | new or rewritten |
| 4 | `/\b(ipad)[\d,]*[; ].+?(?:ios\|ipados\|mac os)/i`<br>`/apple\w+\/.+\((ipad)/i`<br>1.0.42 L427 | model ← $1; vendor = "Apple"; type = "tablet" | some regexes new or rewritten |
| 5 | L429 | as in 1.0.42 | baseline |
| 6 | L433 | as in 1.0.42 | baseline |
| 7 | L437 | as in 1.0.42 | baseline |
| 8 | L439 | as in 1.0.42 | baseline |
| 9 | L443 | as in 1.0.42 | baseline |
| 10 | `/(?:huawei) ?([-\w ]+)[;\)]/i`<br>`/\b(nexus 6p\|\w{2,4}e?-[atu]?[ln][\dx][012359c][adnt]?)\b(?!.+d\/s)/i` | model ← $1; vendor = "Huawei"; type = "mobile" | new or rewritten |
| 11 | 1.0.42 L450<br>`/\b(?:xiao)?((?:red)?mi[-_ ]?pad[\w- ]*)(?: bui\|\))/i` | model ← $1 with /_/g → " "; vendor = "Xiaomi"; type = "tablet" | some regexes new or rewritten |
| 12 | `/droid.+; (poco[\w ]+)(?: bui\|\))/i`<br>`/\b(m2\d{3}j\d\d[a-z]{2})(?: bui\|\))/i`<br>1.0.42 L455<br>1.0.42 L456<br>`/droid.+; (redmi[\-_ ]?(?:note\|k)?[\w_ ]+)(?: bui\|\))/i`<br>`/oid[^\)]+; (m?[12]\d[01]\d\w{3,6})( bui\|; wv\|\))/i`<br>`/\b(mi[-_ ]?(?:a\d\|one\|one[_ ]plus\|note lte\|max\|cc\|note)?[_ ]?(?:\d{0,2}\w?)[_ ]?(?:plus\|se\|lite\|pro)?(?: 5g)?)(?: bui\|\))/i`<br>1.0.42 L460 | model ← $1 with /_/g → " "; vendor = "Xiaomi"; type = "mobile" | some regexes new or rewritten |
| 13 | `/droid.+; ((?:ac\|be\|in\|kb)20[0-2]\d\|(?:de\|dn\|eb\|le\|mt)21[0-2]\d\|(?:gm\|hd)19[0-2]\d\|ne22[0-2]\d\|p[g-l]\w110\|cph2[3-6]\d[13579])\b/i`<br>1.0.42 L522 | model ← $1; vendor = "OnePlus"; type = "mobile" | some regexes new or rewritten |
| 14 | L464, L465 | as in 1.0.42 | baseline |
| 15 | L467 | as in 1.0.42 | baseline |
| 16 | `/(vivo (?:5\|s\|x)[\w\+ ]*?)(?: bui\|\))/i` | model ← $1; vendor = "BLU"; type = "mobile" | new or rewritten |
| 17 | L471, L472 | as in 1.0.42 | baseline |
| 18 | L476 | as in 1.0.42 | baseline |
| 19 | L496, L497 | as in 1.0.42 | baseline |
| 20 | `/lenovo[-_ ]?([-\w ]+?)(?: bui\|\)\|\/)/i` | model ← $1; vendor = "Lenovo"; type = "mobile" | new or rewritten |
| 21 | 1.0.42 L480<br>`/\bmot(?:orola)?[- ]([\w ]+?)(?: bui\|\))/i`<br>`/((?:moto(?! 360)[-\w\(\) ]+\|xt\d{3,4}[cgkosw\+]?[-\d]*\|nexus 6)(?= bui\|\)))/i` | model ← $1; vendor = "Motorola"; type = "mobile" | some regexes new or rewritten |
| 22 | L484 | as in 1.0.42 | baseline |
| 23 | L488 | as in 1.0.42 | baseline |
| 24 | 1.0.42 L490<br>`/\blg[-e;\/ ]+(?!.*(?:browser\|netcast\|android tv\|watch\|webos))(\w+)/i`<br>1.0.42 L492 | model ← $1; vendor = "LG"; type = "mobile" | some regexes new or rewritten |
| 25 | L501 | as in 1.0.42 | baseline |
| 26 | 1.0.42 L503<br>`/nokia[-_ ]?(([-\w\. ]*?))(?: bui\|[;\)\/])/i` | model ← $1 with /_/g → " "; type = "mobile"; vendor = "Nokia" | some regexes new or rewritten |
| 27 | L508 | as in 1.0.42 | baseline |
| 28 | `/google (pixelbook(?: go)?)/i` | model ← $1; vendor = "Google" | new or rewritten |
| 29 | `/droid.+; (?:google )?(pixel(?: \d+a?)?(?: pro)?(?: xl)?(?: fold)?)(?: bui\|\))/i`<br>`/droid.+; (g(?:c15s\|d1yq\|ec77\|e2ae\|gh2x\|kv4x\|pj41\|p4bc\|r83y\|tt9q\|ur25\|wvk6\|011a\|013a\|020[aem]\|025[jn]\|1b60\|1f8f\|2ybb\|4s1m\|5nz6\|576d\|8hhn\|8vou))(?: bui\|\))/i` | model ← $1; vendor = "Google"; type = "mobile" | new or rewritten |
| 30 | `/droid.+; (a?\d[0-2]{2}so\|[c-g]\d{4}\|so[-gl]\w+\|xq-\w\w\d\d)(?= bui\|\).+chrome\/(?![1-6]{0,1}\d\.))/i` | model ← $1; vendor = "Sony"; type = "mobile" | new or rewritten |
| 31 | L516, L517 | as in 1.0.42 | baseline |
| 32 | L526, L527, L528 | as in 1.0.42 | baseline |
| 33 | L530 | as in 1.0.42 | baseline |
| 34 | L534 | as in 1.0.42 | baseline |
| 35 | 1.0.42 L536<br>`/(?:blackberry\|\(bb10;) (\w+)/i` | model ← $1; vendor = "BlackBerry"; type = "mobile" | some regexes new or rewritten |
| 36 | L541 | as in 1.0.42 | baseline |
| 37 | L543 | as in 1.0.42 | baseline |
| 38 | L547 | as in 1.0.42 | baseline |
| 39 | L549, L552, L553 | as in 1.0.42 | baseline |
| 40 | `/droid [\w\.]+; ((?:8[14]9[16]\|9(?:0(?:48\|60\|8[01])\|1(?:3[27]\|66)\|2(?:6[69]\|9[56])\|466))[gqswx])(?:_\w{2,3})?(\)\| bui)/i` | model ← $1; vendor = "TCL"; type = "tablet" | new or rewritten |
| 41 | `/droid [\w\.]+; ((?:T430W\|T431A\|T431D\|T431E\|T431P\|T431Q\|T431U\|T506D\|T507A\|T507D\|T507J\|T507U\|T610K\|T612B\|T671E\|T671F\|T671H\|T671O\|T676H\|T676J\|T676K\|T766A\|T766H\|T766J\|T766U\|T767H\|T767W\|T770B\|T770H\|T771H\|T771K\|T773O\|T774B\|T774H\|T775B\|T775H\|T776H\|T776O\|T779W\|T781\|T781H\|T781K\|T781S\|T782H\|T790B\|T790H\|T790S\|T790Y\|T799B\|T810H\|T810S\|T609DL\|4187D\|4188V\|5087Z\|5102L\|6102D\|6102H\|6125A\|6125D\|6125F\|6125H\|6127A\|6127I\|6156D\|6156H\|6159K\|6165A\|6165H))(?:_\w{2,3})?(\)\| bui)/i` | model ← $1; vendor = "TCL"; type = "mobile" | new or rewritten |
| 42 | L561 | as in 1.0.42 | baseline |
| 43 | `/droid.+; ([ab][1-7]-?[0178a]\d\d?)(?: bui\|\))/i` | model ← $1; vendor = "Acer"; type = "tablet" | new or rewritten |
| 44 | L569, L570 | as in 1.0.42 | baseline |
| 45 | L574 | as in 1.0.42 | baseline |
| 46 | L578, L579 | as in 1.0.42 | baseline |
| 47 | L583, L584 | as in 1.0.42 | baseline |
| 48 | L588 | as in 1.0.42 | baseline |
| 49 | `/droid.+; (a(?:015\|059\|06[35]\|142)p?)/i` | model ← $1; vendor = "Nothing"; type = "mobile" | new or rewritten |
| 50 | L596, L597 | as in 1.0.42 | baseline |
| 51 | L599, L600 | as in 1.0.42 | baseline |
| 52 | L604, L605 | as in 1.0.42 | baseline |
| 53 | `/; (blu\|coolpad\|cubot\|hmd\|imo\|infinix\|lava\|oneplus\|tcl\|wiko)[_ ]([-\w\+ ]+?)(?: bui\|\))/i` | vendor ← $1; model ← $2; type = "mobile" | new or rewritten |
| 54 | `/(blackview) ([\w ]+)(?: bui\|\))/i` | vendor = "Blackview"; model ← $2; type = "mobile" | new or rewritten |
| 55 | `/; (bv\d{4,}[-\w ]*\|a200 pro)(?: bui\|\))/i` | model ← $1; vendor = "Blackview"; type = "mobile" | new or rewritten |
| 56 | `/(revvl[\w\+ ]*tab[\w\+ ]*)(?: bui\|\))/i` | model ← $1; vendor = "T-Mobile"; type = "tablet" | new or rewritten |
| 57 | `/(revvl[\w\+ ]+\|tmrv\d*[45]g)(?: bui\|\))/i` | model ← $1; vendor = "T-Mobile"; type = "mobile" | new or rewritten |
| 58 | `/(hisense) ([ehv][\w ]+)\)/i` | vendor ← $1; model ← $2; type = "mobile" | new or rewritten |
| 59 | `/droid[^;]*; (philips) ([svwx]\d{3,4}x?)/i` | vendor ← $1; model ← $2; type = "mobile" | new or rewritten |
| 60 | `/(tecno) (p70[123]\|p904\|[tx]1101)/i` | vendor ← $1; model ← $2; type = "tablet" | new or rewritten |
| 61 | `/; (n159v)/i` | model ← $1; vendor = "HMD"; type = "mobile" | new or rewritten |
| 62 | `/(blackberry\|benq\|palm(?=\-)\|sonyericsson\|acer\|asus(?! zenw)\|dell\|jolla\|meizu\|motorola\|polytron\|tecno\|micromax\|advan)[-_ ]?([-\w]*)/i`<br>1.0.42 L611<br>1.0.42 L612<br>1.0.42 L614 | vendor ← $1; model ← $2; type = "mobile" | some regexes new or rewritten |
| 63 | 1.0.42 L617<br>1.0.42 L618<br>1.0.42 L242 | vendor ← $1; model ← $2; type = "tablet" | same regexes, new assignments or grouping |
| 64 | L628 | as in 1.0.42 | baseline |
| 65 | L630 | as in 1.0.42 | baseline |
| 66 | L675 | as in 1.0.42 | baseline |
| 67 | L677 | as in 1.0.42 | baseline |
| 68 | L679 | as in 1.0.42 | baseline |
| 69 | `/droid.+; ([c6]+\|et5[16]\|mc[239][23]x?\|vc8[03]x?)\)/i` | model ← $1; vendor = "Zebra"; type = "tablet" | new or rewritten |
| 70 | L683 | as in 1.0.42 | baseline |
| 71 | L690 | as in 1.0.42 | baseline |
| 72 | L692 | as in 1.0.42 | baseline |
| 73 | `/netcast.+\((lg)e?, ([-\w]+)/i` | vendor ← $1; model ← $2; type = "smarttv" | new or rewritten |
| 74 | L694 | as in 1.0.42 | baseline |
| 75 | L696 | as in 1.0.42 | baseline |
| 76 | `/crkey.*devicetype\/chromecast/i` | model = "Chromecast Third Generation"; vendor = "Google"; type = "smarttv" | new or rewritten |
| 77 | `/crkey.*devicetype\/([^/]*)/i` | model ← $1 with /^/ → "Chromecast "; vendor = "Google"; type = "smarttv" | new or rewritten |
| 78 | `/fuchsia.*crkey/i` | model = "Chromecast Nest Hub"; vendor = "Google"; type = "smarttv" | new or rewritten |
| 79 | L698 | as in 1.0.42 | baseline |
| 80 | L700 | as in 1.0.42 | baseline |
| 81 | L702 | as in 1.0.42 | baseline |
| 82 | L704, L705 | as in 1.0.42 | baseline |
| 83 | L707 | as in 1.0.42 | baseline |
| 84 | L709 | as in 1.0.42 | baseline |
| 85 | `/(vizio)(?: \|.+model\/)(\w+-\w+)/i` | vendor ← $1; model ← $2; type = "smarttv" | new or rewritten |
| 86 | L711 | as in 1.0.42 | baseline |
| 87 | 1.0.42 L713 | vendor ← trim($1); model ← trim($2); type = "smarttv" | same regexes, new assignments or grouping |
| 88 | 1.0.42 L714 | vendor ← hbbtvVendor($1); model ← trim($2); type = "smarttv" | same regexes, new assignments or grouping |
| 89 | `/(steam deck)/i` | model ← $1; vendor = "Valve"; type = "console" | new or rewritten |
| 90 | `/(retroid) (pocket [^\)]+)/i` | vendor ← $1; model ← $2; type = "console" | new or rewritten |
| 91 | `/droid.+; (gr0006)(?: bui\|\))/i` | model ← $1; vendor = "Logitech"; type = "console" | new or rewritten |
| 92 | 1.0.42 L726<br>`/(nintendo) (\w+)/i` | vendor ← $1; model ← $2; type = "console" | some regexes new or rewritten |
| 93 | L729 | as in 1.0.42 | baseline |
| 94 | L731 | as in 1.0.42 | baseline |
| 95 | L733 | as in 1.0.42 | baseline |
| 96 | L751 | as in 1.0.42 | baseline |
| 97 | L753 | as in 1.0.42 | baseline |
| 98 | L755 | as in 1.0.42 | baseline |
| 99 | L757 | as in 1.0.42 | baseline |
| 100 | `/(pico) ([\w ]+?) os/i` | vendor ← $1; model ← $2; type = "xr" | new or rewritten |
| 101 | 1.0.42 L764 | model ← $1; vendor = "Google"; type = "xr" | same regexes, new assignments or grouping |
| 102 | `/(quest(?: \d\w*\| pro\|s)?).*vr/i` | model ← $1; vendor = "Facebook"; type = "xr" | new or rewritten |
| 103 | `/mobile vr; rv.+firefox/i` | type = "xr" | new or rewritten |
| 104 | `/droid.+; ([\w- ]+) (?:android[- ]?tv\|google[- ]?tv\|smart[- ]?tv)/i` | model ← $1; type = "smarttv" | new or rewritten |
| 105 | `/\b(android[- ]?tv\|smart[- ]?tv\|opera tv\|tv; rv:\|large screen[\w ]+safari)\b/i` | type = "smarttv" | new or rewritten |
| 106 | L740 | as in 1.0.42 | baseline |
| 107 | L742, L743 | as in 1.0.42 | baseline |
| 108 | L745 | as in 1.0.42 | baseline |
| 109 | L747 | as in 1.0.42 | baseline |
| 110 | L749 | as in 1.0.42 | baseline |
| 111 | L775 | as in 1.0.42 | baseline |
| 112 | L777 | as in 1.0.42 | baseline |
| 113 | L779 | as in 1.0.42 | baseline |
| 114 | L781 | as in 1.0.42 | baseline |
| 115 | `/droid .+?; ([^;]+?)(?: bui\|; wv\)\|\) applew).+?mobile safari/i` | model ← $1; type = "mobile" | new or rewritten |
| 116 | `/droid .+?; ([^;]+?)(?: bui\|\) applew).+?\d safari/i` | model ← $1; type = "tablet" | new or rewritten |
| 117 | L792 | as in 1.0.42 | baseline |
| 118 | L794 | as in 1.0.42 | baseline |
| 119 | L796 | as in 1.0.42 | baseline |

## 3. What happened to the 1.0.42 rules that are not reused verbatim

"not present verbatim" means 2.0.11 does not behave as if that exact regex were in the list. Its job is done by a rewritten row, or it is gone.

| 1.0.42 lines | Fate in 2.0.11 |
|---|---|
| L423 | L423 → not present verbatim |
| L425, L426, L427 | L425 → not present verbatim, L426 → not present verbatim, L427 → rule #4 |
| L445, L446 | L445 → not present verbatim, L446 → not present verbatim |
| L450, L451 | L450 → rule #11, L451 → not present verbatim |
| L454, L455, L456, L457, L458, L459, L460 | L454 → not present verbatim, L455 → rule #12, L456 → rule #12, L457 → not present verbatim, L458 → not present verbatim, L459 → not present verbatim, L460 → rule #12 |
| L480, L481, L482 | L480 → rule #21, L481 → not present verbatim, L482 → not present verbatim |
| L490, L491, L492 | L490 → rule #24, L491 → not present verbatim, L492 → rule #24 |
| L503, L504 | L503 → rule #26, L504 → not present verbatim |
| L510 | L510 → not present verbatim |
| L514 | L514 → not present verbatim |
| L521, L522 | L521 → not present verbatim, L522 → rule #13 |
| L536, L537 | L536 → rule #35, L537 → not present verbatim |
| L557 | L557 → not present verbatim |
| L565 | L565 → not present verbatim |
| L592 | L592 → not present verbatim |
| L608, L610, L611, L612, L613, L614 | L608 → not present verbatim, L610 → not present verbatim, L611 → rule #62, L612 → rule #62, L613 → not present verbatim, L614 → rule #62 |
| L617, L618, L242, L620, L621, L622, L623, L624, L625 | L617 → rule #63, L618 → rule #63, L242 → rule #63, L620 → not present verbatim, L621 → not present verbatim, L622 → not present verbatim, L623 → not present verbatim, L624 → not present verbatim, L625 → not present verbatim |
| L632 | L632 → not present verbatim |
| L634 | L634 → not present verbatim |
| L636 | L636 → not present verbatim |
| L638 | L638 → not present verbatim |
| L640 | L640 → not present verbatim |
| L642 | L642 → not present verbatim |
| L644 | L644 → not present verbatim |
| L646 | L646 → not present verbatim |
| L648 | L648 → not present verbatim |
| L650 | L650 → not present verbatim |
| L652 | L652 → not present verbatim |
| L654 | L654 → not present verbatim |
| L656, L657 | L656 → not present verbatim, L657 → not present verbatim |
| L659 | L659 → not present verbatim |
| L661 | L661 → not present verbatim |
| L663 | L663 → not present verbatim |
| L665 | L665 → not present verbatim |
| L667 | L667 → not present verbatim |
| L669 | L669 → not present verbatim |
| L671 | L671 → not present verbatim |
| L673 | L673 → not present verbatim |
| L681 | L681 → not present verbatim |
| L713, L714 | L713 → rule #87, L714 → rule #88 |
| L717 | L717 → not present verbatim |
| L719 | L719 → not present verbatim |
| L726, L727 | L726 → rule #92, L727 → not present verbatim |
| L764 | L764 → rule #101 |
| L766 | L766 → not present verbatim |
| L768 | L768 → not present verbatim |
| L788 | L788 → not present verbatim |
| L790 | L790 → not present verbatim |

## 4. Catalogue notes

### Notes on individual rules

- **Pico.** Needs ` os` after the model, and the model is captured lazily: `pico 4 x os5` gives model `"4 x"`, `pico 4  os5` gives `"4 "`, and `pico 4` gives `{}`. The vendor is the UA's own spelling.
- **Quest.** The model is `quest`, `quest <digit...>`, `quest pro` or `quests`. `questx vr` gives model `quest`.
- **Blackview.** The token may sit anywhere, `xblackview A1)` included. The model runs to ` bui` or `)`. The vendor is always `Blackview`.
- **Philips.** The vendor is the UA's own spelling: `android 4; philips w737 build/x` gives vendor `philips`.
- **POCO.** Needs `droid`, then at least one character, then `; poco`. `droid; poco 1)` and `(poco 1)` give `{}`.
- **iPad behind an Apple token.** `apple\w+/`, at least one character, then `(ipad`. `AppleWebKit/537.3(ipad-6` gives Apple iPad (model `ipad`). `apple/1(ipad` and `AppleWebKit/(ipad` give `{}`.
- **Unidentified Android phones.** The 1.0.42 rule whose trailing context is ` mobile safari` no longer needs the space before `mobile`: `;Mobile Safari` and `xMobile Safari` qualify.
- **Tesla** is recognised by the core, not by the Vehicles extension.

The rules below were found in the second probing round (SOURCES §3). Each one is backed by `probe:<topic>` lines in `golden/core.jsonl.gz`.

- **TCL, rule 41.**
  - The tablet regex (1.0.42) and the new phone regex share one suffix rule. After the code, an optional `_` plus 2 or 3 word characters is allowed before ` bui` or `)`. It is not part of the model.
    - `T790Y_EEA)` gives model `T790Y`.
    - `T790Y_1)`, `T790YY)` and `9137WW)` give no vendor.
  - The phone codes are a closed list, as written in the table: `T430W` to `T810S`, `T781`, `T609DL`, and 17 numeric codes from `4187D` to `6165H`.
  - The context must be `droid <version>; ` with exactly one space after `;`.
- **Zebra, rule 69.** The first alternative is any run of the letters `c`/`C` and the digit `6`. So `C)`, `66)` and `6c6)` all give Zebra tablets. `C6666` is taken earlier by Sony.
- **Nothing, rule 49.** Codes `A015`, `A059`, `A063`, `A065` and `A142`, each with an optional `P`. Nothing has to follow: `A0599)` gives model `A059`.
- **Blackview, rule 55.** `; `, then `BV` with 4 or more digits and then any of `[-\w ]` (greedy), or exactly `A200 Pro`, followed by ` bui` or `)`. No `droid` is needed.
  - `(x; BV9300 bui)` gives model `BV9300 bui`, because the greedy run takes the text before `)`.
  - `(x; BV9300 Build/x)` gives `BV9300`.
- **T-Mobile, rules 56 and 57.** `revvl` followed by one or more of `[\w+ ]` (greedy) then ` bui` or `)`. It is a tablet when that model contains `tab`, and a phone otherwise. `tmrv`, optional digits, then `4g` or `5g` is a phone. Neither needs a word boundary: `xREVVL 6)` gives `REVVL 6`. `REVVL)` alone gives no vendor.
- **Hisense, rule 58.** `hisense ` then a model that starts with `e`, `h` or `v` and continues with `[\w ]`, immediately followed by `)`.
  - `Hisense E50)` matches.
  - `Hisense E50 Build/x)`, `Hisense U40)` and `Hisense E)` do not.
- **Tecno tablets, rule 60.** `tecno ` then `P701`, `P702`, `P703`, `P904`, `T1101` or `X1101`, with no boundary after. `TECNO P7015` gives `P701`. The vendor is the UA's spelling.
- **HMD, rule 61.** `; N159V` anywhere. `N159VL` gives `N159V`.
- **Sony, rule 30.** `xq-` followed by two word characters and two digits, for example `XQ-DQ72`, inside the 1.0.42 Sony regex and its look-ahead.
- **Philips, rule 59.** One optional `x` after the digits is part of the model: `Philips S562XX` gives `S562X`.
- **Motorola, rule 21.** The `moto` model may contain `-`: `moto g stylus 5G - 2024` gives Motorola with that whole model.
- **Xiaomi Pad, rule 11.** An optional `xiao` before `mi pad`: `Xiaomi Pad 6` gives model `mi Pad 6`.
- **iPhone/iPod, rule 3.** The token may also end with `)`: `Spark/3.0 (iPhone)` gives Apple iPhone.
- **Huawei, rule 10.** The final optional letter of the generic model code may be `t`: `HRY-LX1T` gives Huawei.
- **Vizio, rule 85.** `vizio`, then either one space or any text and `model/`, then a model of the form word, `-`, word. `VIZIO V505-J09-K` gives `V505-J09`.
- **Retroid, rule 90.** `retroid pocket ` then everything up to the next `)`: `Retroid Pocket 3+ Build/RQ3A)` gives model `Pocket 3+ Build/RQ3A`.
- **Logitech, rule 91.** Exactly `GR0006` after `droid…; `, followed by ` bui` or `)`.

## 5. Agreement

Field agreement with 2.0.11 on `golden/core.jsonl.gz`. "corpus" is the 32,614 real-world, documentation and MIT-test UAs. "probe" is the 8,002 UAs the author wrote in the second probing round (`src` = `probe:<topic>`). "fuzz" is the 18,000 token-fuzz UAs (`src` = `fuzz:<seed>`). The number in brackets is the count of differing lines.

| field | set | alpha.3 (MIT) | 1.0.42 (baseline) | this specification (lab model) |
|---|---|---|---|---|
| device.type | corpus | 95.58% (1443) | 95.71% (1398) | 100.00% (0) |
| device.type | probe | 95.45% (364) | 96.38% (290) | 100.00% (0) |
| device.type | fuzz | 95.24% (856) | 97.21% (502) | 99.99% (1) |
| device.vendor | corpus | 94.06% (1937) | 95.00% (1632) | 100.00% (0) |
| device.vendor | probe | 92.48% (602) | 93.58% (514) | 100.00% (0) |
| device.vendor | fuzz | 94.25% (1035) | 96.61% (611) | 99.99% (1) |
| device.model | corpus | 93.96% (1970) | 95.05% (1613) | 100.00% (0) |
| device.model | probe | 96.55% (276) | 96.83% (254) | 100.00% (0) |
| device.model | fuzz | 94.17% (1050) | 97.19% (506) | 99.99% (1) |

### Which changes close which gaps

Each line below is one change of the lab model relative to 1.0.42, which is one hunk of a zero-context diff. The count is the largest number of golden core lines (all 58,616) on which one field of this component becomes wrong when only that change is reverted. The fields that break are listed. Only the fields of this component are counted: the components are independent, so a break elsewhere would be an artefact of reverting a hunk out of context. The counts exclude the lines that the lab model already gets wrong (README, Agreement).

Changes with a count of 0 were motivated by probes and fuzz lines rather than by the corpus. They are kept because 2.0.11 behaves that way.

| lines broken | regex added by the change (or removed, if marked) | fields broken |
|---|---|---|
| 4085 | `(removed) /(ideatab[-\w ]+\|602lv\|d-42a\|a101lv\|a2109a\|a3500-hv\|s[56]000\|pb-6505[my]\|tb-?x?\d{3,4}(?:f[cu]\|xu\|[a` | device.type 4085, device.vendor 4085, device.model 2 |
| 707 | `/\bmot(?:orola)?[- ]([\w ]+?)(?: bui\|\))/i,` | device.vendor 707, device.model 672, device.type 643 |
| 578 | `/(ideatab[-\w ]+\|602lv\|d-42a\|a101lv\|a2109a\|a3500-hv\|s[56]000\|pb-6505[my]\|tb-?x?\d{3,4}(?:f[cu]\|xu\|[a` | device.vendor 578, device.model 550, device.type 250 |
| 436 | `/\blg[-e;\/ ]+(?!.*(?:browser\|netcast\|android tv\|watch\|webos))(\w+)/i,` | device.model 436, device.type 345, device.vendor 314 |
| 407 | `/nokia[-_ ]?(([-\w\. ]*?))(?: bui\|[;\)\/])/i` | device.model 407, device.type 397, device.vendor 401 |
| 368 | `/; (blu\|coolpad\|cubot\|hmd\|imo\|infinix\|lava\|oneplus\|tcl\|wiko)[_ ]([-\w\+ ]+?)(?: bui\|\))/i` | device.vendor 368, device.model 263, device.type 149 |
| 276 | `(removed) /(u304aa)/i` | device.type 225, device.vendor 276, device.model 220 |
| 231 | `/(moto 360)/i` | device.type 231, device.vendor 101, device.model 107 |
| 138 | `/droid [\w\.]+; ((?:T430W\|T431A\|T431D\|T431E\|T431P\|T431Q\|T431U\|T506D\|T507A\|T507D\|T507J\|T507U\|T610K\` | device.vendor 138, device.type 36, device.model 40 |
| 90 | `/hbbtv\/\d+\.\d+\.\d+ +\([\w\+ ]*; *([\w\d][^;]*);([^;]*)/i` | device.type 90, device.vendor 90, device.model 90 |
| 77 | `/(steam deck)/i` | device.type 77, device.vendor 77, device.model 71 |
| 47 | `/droid.+; (redmi[\-_ ]?(?:note\|k)?[\w_ ]+)(?: bui\|\))/i,` | device.vendor 47, device.model 31, device.type 7 |
| 43 | `/droid.+; ([ab][1-7]-?[0178a]\d\d?)(?: bui\|\))/i` | device.vendor 43, device.model 43, device.type 35 |
| 39 | `/(?:blackberry\|\(bb10;) (\w+)/i` | device.model 39, device.vendor 7 |
| 37 | `/(kindle)\/([\w\.]+)/i` | device.type 25, device.vendor 37, device.model 37 |
| 35 | `(removed) /; (hmd\|imo) ([\w ]+?)(?: bui\|\))/i,` | device.type 32, device.vendor 35, device.model 35 |
| 34 | `/droid.+; ([c6]+\|et5[16]\|mc[239][23]x?\|vc8[03]x?)\)/i` | device.type 17, device.vendor 34 |
| 28 | `/(vivo (?:5\|s\|x)[\w\+ ]*?)(?: bui\|\))/i` | device.vendor 28, device.model 26, device.type 2 |
| 21 | `/\b(ipad)[\d,]*[; ].+?(?:ios\|ipados\|mac os)/i,` | device.type 21, device.vendor 21, device.model 21 |
| 20 | `/(?:huawei) ?([-\w ]+)[;\)]/i,` | device.model 20, device.vendor 5 |
| 20 | `/droid.+; ((?:ac\|be\|in\|kb)20[0-2]\d\|(?:de\|dn\|eb\|le\|mt)21[0-2]\d\|(?:gm\|hd)19[0-2]\d\|ne22[0-2]\d\|p[g` | device.vendor 20, device.model 4 |
| 20 | `/droid.+; (a?\d[0-2]{2}so\|[c-g]\d{4}\|so[-gl]\w+\|xq-\w\w\d\d)(?= bui\|\).+chrome\/(?![1-6]{0,1}\d\.))/i` | device.vendor 20, device.type 10 |
| 13 | `/(vizio)(?: \|.+model\/)(\w+-\w+)/i` | device.type 13, device.vendor 13, device.model 13 |
| 12 | `/\b(?:xiao)?((?:red)?mi[-_ ]?pad[\w- ]*)(?: bui\|\))/i` | device.type 6, device.vendor 12, device.model 12 |
| 11 | `/netcast.+\((lg)e?, ([-\w]+)/i` | device.model 11 |
| 9 | `/(?:\/\|\()(ip(?:hone\|od)[\w, ]*)(?:\/\|;\|\))/i` | device.vendor 9, device.model 9, device.type 2 |
| 9 | `/droid.+; (a(?:015\|059\|06[35]\|142)p?)/i` | device.vendor 9, device.model 8 |
| 8 | `/droid [\w\.]+; ((?:8[14]9[16]\|9(?:0(?:48\|60\|8[01])\|1(?:3[27]\|66)\|2(?:6[69]\|9[56])\|466))[gqswx])(?:_\w` | device.type 4, device.vendor 8, device.model 8 |
| 7 | `/crkey.*devicetype\/chromecast/i` | device.model 7 |
| 4 | `/(nintendo) (\w+)/i` | device.type 4, device.vendor 4, device.model 4 |
| 3 | `/google (pixelbook(?: go)?)/i` | device.type 2, device.vendor 3, device.model 2 |
| 1 | `/droid.+; (poco[\w ]+)(?: bui\|\))/i,` | device.type 1, device.vendor 1, device.model 1 |
| 1 | `/\b(roku)[\dx]*[\)\/]((?:dvp-)?[\d\.]*)/i` | device.vendor 1 |
| 1 | `(removed) /(moto 360)/i` | device.type 1, device.vendor 1, device.model 1 |

1 further changes in this component break no golden line when reverted alone. 2 change(s) could not be reverted in isolation without breaking the syntax of the lab model, so they were not measured.

## 6. Examples

For each changed or new row, up to three golden lines whose decisive match is that row (corpus lines first), with 2.0.11's output for this component.

**device #3** (423 corpus UAs decided here)

- `(iPod)` → `{"type":"mobile","vendor":"Apple","model":"iPod"}`
- `(iPhone)` → `{"type":"mobile","vendor":"Apple","model":"iPhone"}`
- `(iphone)` → `{"type":"mobile","vendor":"Apple","model":"iphone"}`

**device #4** (68 corpus UAs decided here)

- `Discord/52.0 (iPad; iOS 14.4; Scale/2.00)` → `{"type":"tablet","vendor":"Apple","model":"iPad"}`
- `ipad; 120.0.0.0) (av ) (ios;fbsv/)120.0.0.0) (epiphany-5.0) (! zenw/1_2` → `{"type":"tablet","vendor":"Apple","model":"ipad"}`

**device #10** (614 corpus UAs decided here)

- `MOT-L72` → `{"type":"mobile","vendor":"Huawei","model":"MOT-L72"}`
- `SIE-AL21` → `{"type":"mobile","vendor":"Huawei","model":"SIE-AL21"}`
- `Android/1.0 (hwu8185 HuaweiU8185)` → `{"type":"mobile","vendor":"Huawei","model":"U8185"}`

**device #11** (36 corpus UAs decided here)

- `Dalvik/2.1.0 (Linux; U; Android 14; 23073RPBFG Build/UKQ1.231003.002)` → `{"type":"tablet","vendor":"Xiaomi","model":"23073RPBFG"}`
- `Mozilla/5.0 (Linux; Android 12; Mi Pad 4) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"tablet","vendor":"Xiaomi","model":"Mi Pad 4"}`
- `Mozilla/5.0 (Linux; Android 14; 24018RPACC) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/110.0.0.0 Safari/537.36` → `{"type":"tablet","vendor":"Xiaomi","model":"24018RPACC"}`

**device #12** (146 corpus UAs decided here)

- `Linux; U; Android 13; Mi 10 Pro Build/TKQ1.221114.001` → `{"type":"mobile","vendor":"Xiaomi","model":"Mi 10 Pro"}`
- `Dalvik/1.6.0 (Linux; U; Android 4.4.4; MI PAD MIUI/5.1.9)` → `{"type":"mobile","vendor":"Xiaomi","model":"MI PAD"}`
- `Dalvik/2.1.0 (Linux; U; Android 9; POCOPHONE F1 MIUI/9.6.27)` → `{"type":"mobile","vendor":"Xiaomi","model":"POCOPHONE F1"}`

**device #13** (21 corpus UAs decided here)

- `Mozilla/5.0 (Linux; Android 13; CPH2413) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/111.0.0.0 Mobile Safari/537.36` → `{"type":"mobile","vendor":"OnePlus","model":"CPH2413"}`
- `Mozilla/5.0 (Linux; Android 11; KB2005) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/85.0.4183.127 Mobile Safari/537.36` → `{"type":"mobile","vendor":"OnePlus","model":"KB2005"}`
- `Mozilla/5.0 (Linux; Android 10; IN2025) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/80.0.3987.119 Mobile Safari/537.36` → `{"type":"mobile","vendor":"OnePlus","model":"IN2025"}`

**device #16** (28 corpus UAs decided here)

- `Mozilla/5.0 (Linux; U; Android 2.3.6; zh-cn; vivo S1 Build/GRK39F) AppleWebKit/533.1 (KHTML, like Gecko) Version/4.0 Mobile Safari/533.1` → `{"type":"mobile","vendor":"BLU","model":"vivo S1"}`
- `Mozilla/5.0 (Linux; Android 2.3.5; En-US; Vivo S3 Build/GRJ90) AppleWebKit/535.19 (KHTML, Like Gecko) Chrome/18.0.1025.166 Safari/535.19` → `{"type":"mobile","vendor":"BLU","model":"Vivo S3"}`
- `Mozilla/5.0 (Linux; U; Android 4.1.1; de-; vivo X1 Build/JRO03C) AppleWebKit/534.30 (KHTML, like Gecko) Version/4.0 Mobile Safari/534.30` → `{"type":"mobile","vendor":"BLU","model":"vivo X1"}`

**device #20** (347 corpus UAs decided here)

- `LENOVO-GYM/1.0` → `{"type":"mobile","vendor":"Lenovo","model":"GYM"}`
- `LENOVO-E303/2.0` → `{"type":"mobile","vendor":"Lenovo","model":"E303"}`
- `LENOVO-i919/66R` → `{"type":"mobile","vendor":"Lenovo","model":"i919"}`

**device #21** (315 corpus UAs decided here)

- `MOZILLA40 (COMPATIBLE MSIE 60 LINUX MOTOROLA A910I 781) MOT-A910I` → `{"type":"mobile","vendor":"Motorola","model":"A910I 781"}`
- `QQBrowser/14 (Linux; U; 2.2.2; en-us; Motorola XT316 BUILD/FRG83G) Mobile/0050` → `{"type":"mobile","vendor":"Motorola","model":"XT316"}`
- `stagefright/1.2 (Linux;Android 4.0.4;Motorola XOOM 2 Build/7.7.1-128_MZ616-12)` → `{"type":"mobile","vendor":"Motorola","model":"XOOM 2"}`

**device #24** (1731 corpus UAs decided here)

- `LG U+` → `{"type":"mobile","vendor":"LG","model":"U"}`
- `LG 245` → `{"type":"mobile","vendor":"LG","model":"245"}`
- `LG-535` → `{"type":"mobile","vendor":"LG","model":"535"}`

**device #26** (1031 corpus UAs decided here)

- `NokiaN70-1/` → `{"type":"mobile","vendor":"Nokia","model":"N70-1"}`
- `Nokia5510/1.0` → `{"type":"mobile","vendor":"Nokia","model":"5510"}`
- `Nokia MfE/1.1` → `{"type":"mobile","vendor":"Nokia","model":"MfE"}`

**device #28** (2 corpus UAs decided here)


**device #29** (31 corpus UAs decided here)

- `FairEmail/1.2066 (Android 13; Pixel 7)` → `{"type":"mobile","vendor":"Google","model":"Pixel 7"}`
- `Mozilla/5.0 (Linux; Android 9; Pixel XL) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/70.0.3538.110 Mobile Safari/537.36` → `{"type":"mobile","vendor":"Google","model":"Pixel XL"}`
- `Mozilla/5.0 (Linux; Android 10; Pixel 4) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/78.0.3904.108 Mobile Safari/537.36` → `{"type":"mobile","vendor":"Google","model":"Pixel 4"}`

**device #30** (122 corpus UAs decided here)

- `Mozilla/5.0 (Linux; Android 12; C6666) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"mobile","vendor":"Sony","model":"C6666"}`
- `Mozilla/5.0 (Linux; Android 12; XQ-DQ72) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"mobile","vendor":"Sony","model":"XQ-DQ72"}`
- `Mozilla/5.0 (Linux; Android 12; XQ-AA00) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"mobile","vendor":"Sony","model":"XQ-AA00"}`

**device #35** (59 corpus UAs decided here)

- `BlackBerry 7730: BlackBerry7730/3.7.0 UNTRUSTED/1.0` → `{"type":"mobile","vendor":"BlackBerry","model":"7730"}`
- `Mozilla/5.0 (BlackBerry; U; BlackBerry 9360; ar) AppleWebKit/534.11 +(KHTML` → `{"type":"mobile","vendor":"BlackBerry","model":"9360"}`
- `Mozilla/5.0 (BlackBerry; U; BlackBerry 9900; ar) AppleWebKit/534.11 +(KHTML` → `{"type":"mobile","vendor":"BlackBerry","model":"9900"}`

**device #40** (111 corpus UAs decided here)

- `Mozilla/5.0 (Linux; droid 12; 9137W)` → `{"type":"tablet","vendor":"TCL","model":"9137W"}`
- `Mozilla/5.0 (Linux; Android 11; 9296Q) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/109.0.0.0 Safari/537.36` → `{"type":"tablet","vendor":"TCL","model":"9296Q"}`
- `Mozilla/5.0 (Linux; Android 11; 9080G) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/108.0.0.0 Safari/537.36` → `{"type":"tablet","vendor":"TCL","model":"9080G"}`

**device #41** (138 corpus UAs decided here)

- `Mozilla/5.0 (Linux; droid 12; T790Y)` → `{"type":"mobile","vendor":"TCL","model":"T790Y"}`
- `Mozilla/5.0 (Linux; droid 12; 6125F)` → `{"type":"mobile","vendor":"TCL","model":"6125F"}`
- `Mozilla/5.0 (Linux; Android 12; T781) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"mobile","vendor":"TCL","model":"T781"}`

**device #43** (56 corpus UAs decided here)

- `Mozilla/5.0 (Linux; Android 4.0.3; A500 Build/IML74K) AppleWebKit/535.19 (KHTML` → `{"type":"tablet","vendor":"Acer","model":"A500"}`
- `Mozilla/5.0 (Linux; Android 12; A111) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36` → `{"type":"tablet","vendor":"Acer","model":"A111"}`
- `Mozilla/5.0 (Linux; Android 12; A185) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36` → `{"type":"tablet","vendor":"Acer","model":"A185"}`

**device #49** (28 corpus UAs decided here)

- `Mozilla/5.0 (Linux; Android 14; A063) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36` → `{"type":"mobile","vendor":"Nothing","model":"A063"}`
- `Mozilla/5.0 (Linux; Android 14; A065) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36` → `{"type":"mobile","vendor":"Nothing","model":"A065"}`
- `Mozilla/5.0 (Linux; Android 14; A142) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36` → `{"type":"mobile","vendor":"Nothing","model":"A142"}`

**device #53** (172 corpus UAs decided here)

- `Mozilla/5.0 (Linux; Android 14; HMD Pulse) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Mobile Safari/537.36` → `{"type":"mobile","vendor":"HMD","model":"Pulse"}`
- `Mozilla/5.0 (Linux; Android 12; TCL 30 SE) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36` → `{"type":"mobile","vendor":"TCL","model":"30 SE"}`
- `Mozilla/5.0 (Linux; Android 14; HMD Skyline) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36` → `{"type":"mobile","vendor":"HMD","model":"Skyline"}`

**device #54** (5 corpus UAs decided here)

- `Mozilla/5.0 (Linux; Android 12; Blackview A100) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"mobile","vendor":"Blackview","model":"A100"}`
- `Mozilla/5.0 (Linux; Android 12; Blackview BV9300 Build/TP1A) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"mobile","vendor":"Blackview","model":"BV9300"}`

**device #55** (37 corpus UAs decided here)

- `(; A200 Pro)` → `{"type":"mobile","vendor":"Blackview","model":"A200 Pro"}`
- `(x; BV9300 bu)` → `{"type":"mobile","vendor":"Blackview","model":"BV9300 bu"}`
- `(x; BV9300__ x)` → `{"type":"mobile","vendor":"Blackview","model":"BV9300__ x"}`

**device #56** (16 corpus UAs decided here)

- `Mozilla/5.0 (Linux; Android 12; REVVLTAB) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"tablet","vendor":"T-Mobile","model":"REVVLTAB"}`
- `Mozilla/5.0 (Linux; Android 12; REVVL Tab) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"tablet","vendor":"T-Mobile","model":"REVVL Tab"}`
- `Mozilla/5.0 (Linux; Android 12; REVVL_TAB) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"tablet","vendor":"T-Mobile","model":"REVVL_TAB"}`

**device #57** (63 corpus UAs decided here)

- `REVVL 6)` → `{"type":"mobile","vendor":"T-Mobile","model":"REVVL 6"}`
- `Mozilla/5.0 (Linux; Android 12; REVVL6) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"mobile","vendor":"T-Mobile","model":"REVVL6"}`
- `Mozilla/5.0 (Linux; Android 12; REVVLX) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"mobile","vendor":"T-Mobile","model":"REVVLX"}`

**device #58** (28 corpus UAs decided here)

- `Hisense E50)` → `{"type":"mobile","vendor":"Hisense","model":"E50"}`
- `HISENSE E50)` → `{"type":"mobile","vendor":"HISENSE","model":"E50"}`
- `Hisense E50 )` → `{"type":"mobile","vendor":"Hisense","model":"E50 "}`

**device #59** (25 corpus UAs decided here)

- `Mozilla/5.0 (Linux; Android 12; Philips X818) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"mobile","vendor":"Philips","model":"X818"}`
- `Mozilla/5.0 (Linux; Android 12; Philips S397) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"mobile","vendor":"Philips","model":"S397"}`
- `Mozilla/5.0 (Linux; Android 12; Philips W732) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"mobile","vendor":"Philips","model":"W732"}`

**device #60** (24 corpus UAs decided here)

- `Mozilla/5.0 (Linux; Android 12; TECNO P904) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"tablet","vendor":"TECNO","model":"P904"}`
- `Mozilla/5.0 (Linux; Android 12; TECNO P701) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"tablet","vendor":"TECNO","model":"P701"}`
- `Mozilla/5.0 (Linux; Android 12; TECNO P702) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"tablet","vendor":"TECNO","model":"P702"}`

**device #61** (11 corpus UAs decided here)

- `(Linux; N159V)` → `{"type":"mobile","vendor":"HMD","model":"N159V"}`

**device #62** (965 corpus UAs decided here)

- `ASUS-V75` → `{"type":"mobile","vendor":"ASUS","model":"V75"}`
- `ASUS-J100` → `{"type":"mobile","vendor":"ASUS","model":"J100"}`
- `ASUS-J101` → `{"type":"mobile","vendor":"ASUS","model":"J101"}`

**device #63** (20 corpus UAs decided here)

- `Mozilla/4.0 (compatible; Linux 2.6.10) NetFront/3.3 Kindle/1.0 (screen 600x800)` → `{"type":"tablet","vendor":"Kindle","model":"1.0"}`
- `Mozilla/4.0 (compatible; Linux 2.6.22) NetFront/3.4 Kindle/2.0 (screen 600x800)` → `{"type":"tablet","vendor":"Kindle","model":"2.0"}`
- `Mozilla/4.0 (compatible; Linux 2.6.22) NetFront/3.4 Kindle/2.1 (screen 600x800)` → `{"type":"tablet","vendor":"Kindle","model":"2.1"}`

**device #69** (44 corpus UAs decided here)

- `Mozilla/5.0 (Linux; Android 12; 6) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"tablet","vendor":"Zebra","model":"6"}`
- `Mozilla/5.0 (Linux; Android 12; C) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"tablet","vendor":"Zebra","model":"C"}`
- `Mozilla/5.0 (Linux; Android 12; 66) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"tablet","vendor":"Zebra","model":"66"}`

**device #73** (11 corpus UAs decided here)


**device #76** (2 corpus UAs decided here)

- `Mozilla/5.0 (X11; Linux armv7l) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/90.0.4430.225 Safari/537.36 CrKey/1.56.500000 DeviceType/Chromecast` → `{"type":"smarttv","vendor":"Google","model":"Chromecast Third Generation"}`

**device #77** (3 corpus UAs decided here)

- `Mozilla/5.0 (X11; Linux armv7l) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/90.0.4430.225 Safari/537.36 CrKey/1.56.500000 DeviceType/SmartSpeaker` → `{"type":"smarttv","vendor":"Google","model":"Chromecast SmartSpeaker"}`
- `Mozilla/5.0 (Linux; Android 12.0; Build/STTL.240206.002) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/92.0.4515.0 Safari/537.36 CrKey/1.56.500000 DeviceType/AndroidTV` → `{"type":"smarttv","vendor":"Google","model":"Chromecast AndroidTV"}`
- `crkey//v11; devicetype/smartspeaker/v1` → `{"type":"smarttv","vendor":"Google","model":"Chromecast smartspeaker"}`

**device #78** (2 corpus UAs decided here)

- `Mozilla/5.0 (Fuchsia) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36 CrKey/1.56.500000` → `{"type":"smarttv","vendor":"Google","model":"Chromecast Nest Hub"}`

**device #85** (13 corpus UAs decided here)

- `VIZIO V505-J09)` → `{"type":"smarttv","vendor":"VIZIO","model":"V505-J09"}`
- `vizio;model/X-Y` → `{"type":"smarttv","vendor":"vizio","model":"X-Y"}`
- `vizio model/A-B_C.D` → `{"type":"smarttv","vendor":"vizio","model":"A-B_C"}`

**device #87** (10 corpus UAs decided here)

- `Roku/DVP-6.2 (096.02E06005A)` → `{"type":"smarttv","vendor":"Roku","model":"DVP-6.2"}`
- `Roku/DVP-5.0 (025.00E08043A)` → `{"type":"smarttv","vendor":"Roku","model":"DVP-5.0"}`
- `Roku/DVP-5.1 (025.01E01195A)` → `{"type":"smarttv","vendor":"Roku","model":"DVP-5.1"}`

**device #88** (88 corpus UAs decided here)

- `HbbTV/1.1.1 (;Metz;MMS;;;) CE-HTML/1.0` → `{"type":"smarttv","vendor":"Metz","model":"MMS"}`
- `HbbTV/1.1.1 (;Samsung;SmartTV2012;;;) WebKit` → `{"type":"smarttv","vendor":"Samsung","model":"SmartTV2012"}`
- `HbbTV/1.1.1 (;HyperPanel;hytv;;;) NetFront/3.5` → `{"type":"smarttv","vendor":"HyperPanel","model":"hytv"}`

**device #89** (42 corpus UAs decided here)

- `(cros x 1) steam deck` → `{"type":"console","vendor":"Valve","model":"steam deck"}`
- `Mozilla/5.0 (X11; Linux x86_64; Steam Deck) AppleWebKit/537.36 Chrome/120 Safari/537.36` → `{"type":"console","vendor":"Valve","model":"Steam Deck"}`

**device #90** (29 corpus UAs decided here)

- `xRetroid Pocket 3` → `{"type":"console","vendor":"Retroid","model":"Pocket 3"}`
- `Retroid Pocket 5;x` → `{"type":"console","vendor":"Retroid","model":"Pocket 5;x"}`
- `Retroid Pocket (3)` → `{"type":"console","vendor":"Retroid","model":"Pocket (3"}`

**device #91** (6 corpus UAs decided here)

- `Mozilla/5.0 (Linux; Android 12; GR0006) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"console","vendor":"Logitech","model":"GR0006"}`
- `Mozilla/5.0 (Linux; Android 12; gr0006) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"console","vendor":"Logitech","model":"gr0006"}`

**device #92** (50 corpus UAs decided here)

- `Bunjalloo/0.7.6(Nintendo DS;U;en)` → `{"type":"console","vendor":"Nintendo","model":"DS"}`
- `Opera/9.30 (Nintendo Wii; U; ; 3642; en)` → `{"type":"console","vendor":"Nintendo","model":"Wii"}`
- `Opera/9.50 (Nintendo DSi; Opera/446; U; ja)` → `{"type":"console","vendor":"Nintendo","model":"DSi"}`

**device #100** (7 corpus UAs decided here)

- `(pico 4 os5.1; cros x 1)` → `{"type":"xr","vendor":"pico","model":"4"}`
- `Mozilla/5.0 (X11; Linux x86_64; PICO 4 OS5.8.2 like Quest) AppleWebKit/537.36 (KHTML, like Gecko) PicoBrowser/3.3.38 Chrome/105.0.5195.68 VR Safari/537.36` → `{"type":"xr","vendor":"PICO","model":"4"}`
- `Mozilla/5.0 (X11; Linux x86_64; Pico Neo3 Link OS5.8.4.0 like Quest) AppleWebKit/537.36 (KHTML, like Gecko) PicoBrowser/3.3.22 Chrome/105.0.5195.68 VR Safari/537.36` → `{"type":"xr","vendor":"Pico","model":"Neo3 Link"}`

**device #101** (1 corpus UAs decided here)

- `Mozilla/5.0 (Linux; U; Android 4.0.4; en-us; Glass 1 Build/IMM76L; 786362) AppleWebKit/534.30 (KHTML, like Gecko) Version/4.0 Mobile Safari/534.30` → `{"type":"xr","vendor":"Google","model":"Glass"}`

**device #102** (12 corpus UAs decided here)

- `Mozilla/5.0 (X11; Linux x86_64; Quest 3) AppleWebKit/537.36 (KHTML, like Gecko) OculusBrowser/26.2.0.0.10 Chrome/110.0.5481.192 VR Safari/537.36` → `{"type":"xr","vendor":"Facebook","model":"Quest 3"}`
- `Mozilla/5.0 (X11; Linux x86_64; Quest Pro) AppleWebKit/537.36 (KHTML, like Gecko) OculusBrowser/26.2.0.0.10 Chrome/110.0.5481.192 VR Safari/537.36` → `{"type":"xr","vendor":"Facebook","model":"Quest Pro"}`
- `Mozilla/5.0 (X11; Linux x86_64; Quest) AppleWebKit/537.36 (KHTML, like Gecko) OculusBrowser/26.2.0.0.10 SamsungBrowser/4.0 Chrome/110.0.5481.192 VR Safari/537.36` → `{"type":"xr","vendor":"Facebook","model":"Quest"}`

**device #103** (3 corpus UAs decided here)

- `Mozilla/5.0 (Android 7.1.2; Mobile VR; rv:65.0) Gecko/65.0 Firefox/65.0` → `{"type":"xr"}`

**device #104** (7 corpus UAs decided here)

- `Mozilla/5.0 (Linux; Android 4.3.1; MStar Android TV Build/KTU84P) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/48.0.2564.95 Safari/537.36` → `{"type":"smarttv","model":"MStar"}`
- `Mozilla/5.0 (Linux; Android 4.4.2; 4ife 4K Smart TV Box Build/KOT49H) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/30.0.0.0 Safari/537.36 Vinebre` → `{"type":"smarttv","model":"4ife 4K"}`
- `Mozilla/5.0 (Linux; Android 6.0; ONIDA Android TV Build/MRA58K; wv) AppleWebKit/537.36 (KHTML, like Gecko) Version/4.0 Chrome/48.0.2542.0 Mobile Safari/537.36` → `{"type":"smarttv","model":"ONIDA"}`

**device #105** (123 corpus UAs decided here)

- `Mozilla/5.0 (TV; rv:44.0) Gecko/44.0 Firefox/44.0` → `{"type":"smarttv"}`

**device #115** (10181 corpus UAs decided here)

- `Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/159.0.0.0 Mobile Safari/537.36` → `{"type":"mobile","model":"K"}`
- `Mozilla/5.0 (Linux; Android 12; x66) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36` → `{"type":"mobile","model":"x66"}`
- `Mozilla/5.0 (Linux; Android 12; 66x) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Mobile Safari/537.36` → `{"type":"mobile","model":"66x"}`

**device #116** (2240 corpus UAs decided here)

- `Mozilla/5.0 (Linux; Android 4.4; webOS 3.5.2) AppleWebKit/537.36 Chrome/38 Safari/537.36` → `{"type":"tablet","model":"webOS 3.5.2"}`
- `Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/159.0.0.0 Safari/537.36` → `{"type":"tablet","model":"K"}`
- `Mozilla/5.0 (Linux; Android 12; x66) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36` → `{"type":"tablet","model":"x66"}`


## Not determined

- Some upstream device test cases (SOURCES §4.4) still differ. Their vendors are listed in README "Known gaps".
- The relative order of the smart TV vendor rules (Roku, HbbTV, ...) against the consoles was not probed.
