//! Engine rows of spec 04 §2 and CPU rows of spec 07 §2. `L<n>` cites the regex on line n of
//! ua-parser-js 1.0.42 `src/ua-parser.js` (MIT, Copyright © 2012-2025 Faisal Salman).

use crate::reference::dsl::*;

pub(crate) static ENGINE: &[Group] = &[
    // 1: L802
    g(
        &[r"/windows.+ edge\/([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "EdgeHTML")],
    ),
    // 2: L805
    g(&[r"/(arkweb)\/([\w\.]+)/i"], &[cap(NAME), cap(VERSION)]),
    // 3: L808
    g(
        &[r"/webkit\/537\.36.+chrome\/(?!27)([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Blink")],
    ),
    // 4: L811, L812, L813, L814, L815, L817
    g(
        &[
            r"/(presto)\/([\w\.]+)/i",
            r"/(webkit|trident|netfront|netsurf|amaya|lynx|w3m|goanna|servo)\/([\w\.]+)/i",
            r"/ekioh(flow)\/([\w\.]+)/i",
            r"/(khtml|tasman|links)[\/ ]\(?([\w\.]+)/i",
            r"/(icab)[\/ ]([23]\.[\d\.]+)/i",
            r"/\b(libweb)/i",
        ],
        &[cap(NAME), cap(VERSION)],
    ),
    // 5: L819
    g(&[r"/ladybird\//i"], &[fixed(NAME, "LibWeb")]),
    // 6
    g(
        &[r"/(dillo)[\/ ]([\w\.]+)/i", r"/(lightpanda)\/([\w\.]+)/i"],
        &[cap(NAME), cap(VERSION)],
    ),
    // 7: L822
    g(
        &[r"/rv\:([\w\.]{1,9})\b.+(gecko)/i"],
        &[cap(VERSION), cap(NAME)],
    ),
];

pub(crate) static CPU: &[Group] = &[
    // 1: L380
    g(
        &[r"/\b((amd|x|x86[-_]?|wow|win)64)\b/i"],
        &[fixed(ARCHITECTURE, "amd64")],
    ),
    // 2: L383, L384
    g(
        &[r"/(ia32(?=;))/i", r"/\b((i[346]|x)86)(pc)?\b/i"],
        &[fixed(ARCHITECTURE, "ia32")],
    ),
    // 3: L387
    g(
        &[r"/\b(aarch64|arm(v?[89]e?l?|_?64))\b/i"],
        &[fixed(ARCHITECTURE, "arm64")],
    ),
    // 4: L390
    g(
        &[r"/\b(arm(v[67])?ht?n?[fl]p?)\b/i"],
        &[fixed(ARCHITECTURE, "armhf")],
    ),
    // 5: L394
    g(
        &[r"/( (ce|mobile); ppc;|\/[\w\.]+arm\b)/i"],
        &[fixed(ARCHITECTURE, "arm")],
    ),
    // 6: L400
    g(&[r"/ sun4\w[;\)]/i"], &[fixed(ARCHITECTURE, "sparc")]),
    // 7: L403
    g(
        &[
            r"/\b(avr32|ia64(?=;)|68k(?=\))|\barm(?=v([1-7]|[5-7]1)l?|;|eabi)|(irix|mips|sparc)(64)?\b|pa-risc)/i",
        ],
        &[call(ARCHITECTURE, Func::Lower)],
    ),
    // 8: L397
    g(
        &[r"/((ppc|powerpc)(64)?)( mac|;|\))/i"],
        &[replace_then(ARCHITECTURE, "/ower/", "", Func::Lower)],
    ),
    // 9
    g(&[r"/mc680[\dx]0/i"], &[fixed(ARCHITECTURE, "68k")]),
    // 10
    g(&[r"/osf1 alpha/i"], &[fixed(ARCHITECTURE, "alpha")]),
];
