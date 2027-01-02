//! Browser rows 1-36 of spec 03 §2. `L<n>` cites the regex on line n of ua-parser-js 1.0.42
//! `src/ua-parser.js` (MIT, Copyright © 2012-2025 Faisal Salman), copied unchanged.

use crate::reference::dsl::*;

const INAPP: Prop = fixed(TYPE, "inapp");

pub(crate) static GROUPS: &[Group] = &[
    // 1: L220
    g(
        &[r"/\b(?:crmo|crios)\/([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Mobile Chrome")],
    ),
    // 2
    g(
        &[r"/webview.+edge\/([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Edge WebView"), INAPP],
    ),
    // 3: L222
    g(
        &[r"/edg(?:e|ios|a)?\/([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Edge")],
    ),
    // 4: L226, L227, L228
    g(
        &[
            r"/(opera mini)\/([-\w\.]+)/i",
            r"/(opera [mobiletab]{3,6})\b.+version\/([-\w\.]+)/i",
            r"/(opera)(?:.+version\/|[\/ ]+)([\w\.]+)/i",
        ],
        &[cap(NAME), cap(VERSION)],
    ),
    // 5: L230
    g(
        &[r"/opios[\/ ]+([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Opera Mini")],
    ),
    // 6: L232
    g(
        &[r"/\bop(?:rg)?x\/([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Opera GX")],
    ),
    // 7: L234
    g(
        &[r"/\bopr\/([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Opera")],
    ),
    // 8: L238
    g(
        &[r"/\bb[ai]*d(?:uhd|[ub]*[aekoprswx]{5,6})[\/ ]?([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Baidu")],
    ),
    // 9: L240
    g(
        &[r"/\b(?:mxbrowser|mxios|myie2)\/?([-\w\.]*)\b/i"],
        &[cap(VERSION), fixed(NAME, "Maxthon")],
    ),
    // 10: L242, L243, L246, L247, new, new, L252, L253
    g(
        &[
            r"/(kindle)\/([\w\.]+)/i",
            r"/(lunascape|maxthon|netfront|jasmine|blazer|sleipnir)[\/ ]?([\w\.]*)/i",
            r"/(avant|iemobile|slim(?:browser|boat|jet))[\/ ]?([\d\.]*)/i",
            r"/(?:ms|\()(ie) ([\w\.]+)/i",
            r"/(flock|rockmelt|midori|epiphany|silk|skyfire|ovibrowser|bolt|iron|vivaldi|iridium|phantomjs|bowser|qupzilla|falkon|rekonq|puffin|whale(?!.+naver)|qqbrowserlite|duckduckgo|klar|helio|(?=comodo_)?dragon)\/v?([-\w\.]+)/i",
            r"/(brave)\/([\d\.]+)/i",
            r"/(heytap|ovi|115)browser\/([\d\.]+)/i",
            r"/(weibo)__([\d\.]+)/i",
        ],
        &[cap(NAME), cap(VERSION)],
    ),
    // 11
    g(
        &[
            r"/(atlas|bertina|dooble|hibrowser|otter|palemoon|qutebrowser|lg browser)\/v?([-\w\.]+)/i",
            r"/(lightpanda)\/([\w\.]+)/i",
            r"/(steam) (?:clien|gameo|tenf)/i",
        ],
        &[cap(NAME), cap(VERSION)],
    ),
    // 12
    g(
        &[r"/(brave) chrome\/([\d\.]+)/i"],
        &[cap(NAME), cap(VERSION)],
    ),
    // 13
    g(
        &[r"/(aloha)browser\/([\w\.]+)/i"],
        &[cap(NAME), cap(VERSION)],
    ),
    // 14
    g(
        &[r"/(avira)\/([\w\.]+)/i"],
        &[replace(NAME, "/(.+)/", "$1 Secure Browser"), cap(VERSION)],
    ),
    // 15
    g(
        &[r"/norton\/([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Norton Private Browser")],
    ),
    // 16
    g(
        &[
            r"/(qwant)browser\/([\d\.]+)/i",
            r"/(qwant)(?:ios|mobile)\/([\d\.]+)/i",
        ],
        &[cap(NAME), cap(VERSION)],
    ),
    // 17: case-sensitive
    g(
        &[r"/ HBPC\/([\w\.]+)/"],
        &[cap(VERSION), fixed(NAME, "Huawei Browser")],
    ),
    // 18
    g(
        &[r"/(surf)browser\/([\d\.]+)/i"],
        &[cap(NAME), cap(VERSION)],
    ),
    // 19
    g(
        &[r"/ecosia \w+@([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Ecosia")],
    ),
    // 20
    g(
        &[r"/ mms\/([\w\.]+)$/i"],
        &[cap(VERSION), fixed(NAME, "Opera Neon")],
    ),
    // 21: L255
    g(
        &[r"/quark(?:pc)?\/([-\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Quark")],
    ),
    // 22: L257
    g(
        &[r"/\bddg\/([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "DuckDuckGo")],
    ),
    // 23
    g(
        &[r"/(?:\buc? ?browser|(?:juc.+)ucweb|\bucmobile)[\/ ]?([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "UCBrowser")],
    ),
    // 24: L261, L262, L263
    g(
        &[
            r"/microm.+\bqbcore\/([\w\.]+)/i",
            r"/\bqbcore\/([\w\.]+).+microm/i",
            r"/micromessenger\/([\w\.]+)/i",
        ],
        &[cap(VERSION), fixed(NAME, "WeChat")],
    ),
    // 25: L265
    g(
        &[r"/konqueror\/([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Konqueror")],
    ),
    // 26: L267
    g(
        &[r"/trident.+rv[: ]([\w\.]{1,9})\b.+like gecko/i"],
        &[cap(VERSION), fixed(NAME, "IE")],
    ),
    // 27: L269
    g(
        &[r"/ya(?:search)?browser\/([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Yandex")],
    ),
    // 28: L271
    g(
        &[r"/slbrowser\/([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Smart Lenovo Browser")],
    ),
    // 29: L273
    g(
        &[r"/(avast|avg)\/([\w\.]+)/i"],
        &[replace(NAME, "/(.+)/", "$1 Secure Browser"), cap(VERSION)],
    ),
    // 30: L275
    g(
        &[r"/\bfocus\/([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Firefox Focus")],
    ),
    // 31
    g(
        &[r"/ opt\/([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Opera Touch")],
    ),
    // 32: L279
    g(
        &[r"/coc_coc\w+\/([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Coc Coc")],
    ),
    // 33: L281
    g(
        &[r"/dolfin\/([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Dolphin")],
    ),
    // 34: L283
    g(
        &[r"/coast\/([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Opera Coast")],
    ),
    // 35: L285
    g(
        &[r"/miuibrowser\/([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "MIUI Browser")],
    ),
    // 36: L287
    g(
        &[r"/fxios\/([\w\.-]+)/i"],
        &[cap(VERSION), fixed(NAME, "Mobile Firefox")],
    ),
];
