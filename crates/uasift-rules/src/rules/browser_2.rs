//! Browser rows 37-73 of spec 03 §2. `L<n>` cites the regex on line n of ua-parser-js 1.0.42
//! `src/ua-parser.js` (MIT, Copyright © 2012-2025 Faisal Salman), copied unchanged.

use crate::reference::dsl::*;

const INAPP: Prop = fixed(TYPE, "inapp");

pub(crate) static GROUPS: &[Group] = &[
    // 37: L289
    g(
        &[r"/\bqihoobrowser\/?([\w\.]*)/i"],
        &[cap(VERSION), fixed(NAME, "360")],
    ),
    // 38: L291
    g(
        &[r"/\b(qq)\/([\w\.]+)/i"],
        &[replace(NAME, "/(.+)/", "$1Browser"), cap(VERSION)],
    ),
    // 39: L293
    g(
        &[r"/(oculus|sailfish|huawei|vivo|pico)browser\/([\w\.]+)/i"],
        &[replace(NAME, "/(.+)/", "$1 Browser"), cap(VERSION)],
    ),
    // 40: L295
    g(
        &[r"/samsungbrowser\/([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Samsung Internet")],
    ),
    // 41: L297
    g(
        &[r"/metasr[\/ ]?([\d\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Sogou Explorer")],
    ),
    // 42: L299
    g(
        &[r"/(sogou)mo\w+\/([\d\.]+)/i"],
        &[fixed(NAME, "Sogou Mobile"), cap(VERSION)],
    ),
    // 43: L301, L302, L303
    g(
        &[
            r"/(electron)\/([\w\.]+) safari/i",
            r"/(tesla)(?: qtcarbrowser|\/(20\d\d\.[-\w\.]+))/i",
            r"/m?(qqbrowser|2345(?=browser|chrome|explorer))\w*[\/ ]?v?([\w\.]+)/i",
        ],
        &[cap(NAME), cap(VERSION)],
    ),
    // 44
    g(&[r"/(lbbrowser|rekonq|luakit)/i"], &[cap(NAME)]),
    // 45
    g(
        &[r"/version\/([\w\.]+) .+ (brave)$/i"],
        &[cap(VERSION), cap(NAME)],
    ),
    // 46
    g(
        &[r"/chrome-(lighthouse)$/i"],
        &[cap(NAME), fixed(TYPE, "fetcher")],
    ),
    // 47
    g(
        &[r"/wv\).+chrome\/([\w\.]+).+edgw\//i"],
        &[cap(VERSION), fixed(NAME, "Edge WebView2"), INAPP],
    ),
    // 48
    g(
        &[r"/bing(?:sapphire|web)\/([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Bing"), INAPP],
    ),
    // 49
    g(
        &[r"/zalo[a-z\/ ]*([-\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Zalo"), INAPP],
    ),
    // 50: L306
    g(&[r"/\[(linkedin)app\]/i"], &[cap(NAME), INAPP]),
    // 51: L308, new
    g(
        &[
            r"/ome\/([\w\.]+) \w* ?(iron) saf/i",
            r"/ome\/([\w\.]+).+(360)[es]e$/i",
        ],
        &[cap(VERSION), cap(NAME)],
    ),
    // 52: L313
    g(
        &[r"/((?:fban\/fbios|fb_iab\/fb4a)(?!.+fbav)|;fbav\/([\w\.]+);)/i"],
        &[fixed(NAME, "Facebook"), cap(VERSION), INAPP],
    ),
    // 53: new, L316, L317, L318, L319, L320, L321, L322, new
    g(
        &[
            r"/(Klarna)[\/ ]([\w\.]+)/i",
            r"/(kakao(?:talk|story))[\/ ]([\w\.]+)/i",
            r"/(naver)\([^)]*?\b(\d+\.[\w\.]+)/i",
            r"/(daum)apps[\/ ]([\w\.]+)/i",
            r"/safari (line)\/([\w\.]+)/i",
            r"/\b(line)\/([\w\.]+)\/iab/i",
            r"/(alipay)client\/([\w\.]+)/i",
            r"/(twitter)(?:and| f.+e\/([\w\.]+))/i",
            r"/(instagram|snapchat)[\/ ]([-\w\.]+)/i",
        ],
        &[cap(NAME), cap(VERSION), INAPP],
    ),
    // 54
    g(
        &[r"/(chromium)[\/ ]([-\w\.]+)/i"],
        &[cap(NAME), cap(VERSION)],
    ),
    // 55: L325
    g(
        &[r"/\bgsa\/([\w\.]+) .*safari\//i"],
        &[cap(VERSION), fixed(NAME, "GSA"), INAPP],
    ),
    // 56
    g(
        &[r"/(?:musical_ly|trill)(?:.+app_?version\/|_)([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "TikTok"), INAPP],
    ),
    // 57: L330
    g(
        &[r"/headlesschrome(?:\/([\w\.]+)| )/i"],
        &[cap(VERSION), fixed(NAME, "Chrome Headless")],
    ),
    // 58: L333
    g(
        &[r"/ wv\).+(chrome)\/([\w\.]+)/i"],
        &[fixed(NAME, "Chrome WebView"), cap(VERSION), INAPP],
    ),
    // 59: L336
    g(
        &[r"/droid.+ version\/([\w\.]+)\b.+(?:mobile safari|safari)/i"],
        &[cap(VERSION), fixed(NAME, "Android Browser")],
    ),
    // 60
    g(
        &[r"/chrome\/([\w\.]+) mobile/i"],
        &[cap(VERSION), fixed(NAME, "Mobile Chrome")],
    ),
    // 61: L339
    g(
        &[r"/(chrome|omniweb|arora|[tizenoka]{5} ?browser)\/v?([\w\.]+)/i"],
        &[cap(NAME), cap(VERSION)],
    ),
    // 62
    g(
        &[r"/version\/([\w\.\,]+) .*mobile(?:\/\w+ | ?)safari/i"],
        &[cap(VERSION), fixed(NAME, "Mobile Safari")],
    ),
    // 63
    g(
        &[r"/iphone .*mobile(?:\/\w+ | ?)safari/i"],
        &[fixed(NAME, "Mobile Safari")],
    ),
    // 64
    g(
        &[r"/version\/([\w\.\,]+) .*(safari)/i"],
        &[cap(VERSION), cap(NAME)],
    ),
    // 65: L346
    g(
        &[r"/webkit.+?(mobile ?safari|safari)(\/[\w\.]+)/i"],
        &[cap(NAME), fixed(VERSION, "1")],
    ),
    // 66: L349
    g(
        &[r"/(webkit|khtml)\/([\w\.]+)/i"],
        &[cap(NAME), cap(VERSION)],
    ),
    // 67
    g(
        &[r"/^(chatgpt)[\/ ]([\w\.]+)/i"],
        &[cap(NAME), cap(VERSION), INAPP],
    ),
    // 68
    g(
        &[r"/(?:mobile|tablet);.*(firefox)\/([\w\.-]+)/i"],
        &[fixed(NAME, "Mobile Firefox"), cap(VERSION)],
    ),
    // 69: L353
    g(
        &[r"/(navigator|netscape\d?)\/([-\w\.]+)/i"],
        &[fixed(NAME, "Netscape"), cap(VERSION)],
    ),
    // 70: L355
    g(
        &[r"/(wolvic|librewolf)\/([\w\.]+)/i"],
        &[cap(NAME), cap(VERSION)],
    ),
    // 71: L357
    g(
        &[r"/mobile vr; rv:([\w\.]+)\).+firefox/i"],
        &[cap(VERSION), fixed(NAME, "Firefox Reality")],
    ),
    // 72: L359, L360, L361, L363, L365, L366, new, L369, L371
    g(
        &[
            r"/ekiohf.+(flow)\/([\w\.]+)/i",
            r"/(swiftfox)/i",
            r"/(icedragon|iceweasel|camino|chimera|fennec|maemo browser|minimo|conkeror)[\/ ]?([\w\.\+]+)/i",
            r"/(seamonkey|k-meleon|icecat|iceape|firebird|phoenix|palemoon|basilisk|waterfox)\/([-\w\.]+)$/i",
            r"/(firefox)\/([\w\.]+)/i",
            r"/(mozilla)\/([\w\.]+) .+rv\:.+gecko\/\d+/i",
            r"/(mozilla)\/([0-4][\w\.]+)(?!.+compatible)/i",
            r"/(amaya|dillo|doris|icab|ladybird|lynx|mosaic|netsurf|obigo|polaris|w3m|(?:go|ice|up)[\. ]?browser)[-\/ ]?v?([\w\.]+)/i",
            r"/\b(links) \(([\w\.]+)/i",
        ],
        &[cap(NAME), replace(VERSION, "/_/g", ".")],
    ),
    // 73: L374
    g(
        &[r"/(cobalt)\/([\w\.]+)/i"],
        &[cap(NAME), replace(VERSION, r"/[^\d\.]+./", "")],
    ),
];
