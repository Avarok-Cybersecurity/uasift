//! Device rows 63-92 of spec 06 §2. `L<n>` cites the regex on line n of ua-parser-js 1.0.42
//! `src/ua-parser.js` (MIT, Copyright © 2012-2025 Faisal Salman), copied unchanged.

use crate::reference::dsl::*;

const SMARTTV: Prop = fixed(TYPE, "smarttv");

pub(crate) static GROUPS: &[Group] = &[
    // 63: L617, L618, L242
    g(
        &[
            r"/(kobo)\s(ereader|touch)/i",
            r"/(hp).+(touchpad(?!.+tablet)|tablet)/i",
            r"/(kindle)\/([\w\.]+)/i",
        ],
        &[cap(VENDOR), cap(MODEL), fixed(TYPE, "tablet")],
    ),
    // 64: L628
    g(
        &[r"/(surface duo)/i"],
        &[
            cap(MODEL),
            fixed(VENDOR, "Microsoft"),
            fixed(TYPE, "tablet"),
        ],
    ),
    // 65: L630
    g(
        &[r"/droid [\d\.]+; (fp\du?)(?: b|\))/i"],
        &[
            cap(MODEL),
            fixed(VENDOR, "Fairphone"),
            fixed(TYPE, "mobile"),
        ],
    ),
    // 66: L675
    g(
        &[r"/((?:tegranote|shield t(?!.+d tv))[\w- ]*?)(?: b|\))/i"],
        &[cap(MODEL), fixed(VENDOR, "Nvidia"), fixed(TYPE, "tablet")],
    ),
    // 67: L677
    g(
        &[r"/(sprint) (\w+)/i"],
        &[cap(VENDOR), cap(MODEL), fixed(TYPE, "mobile")],
    ),
    // 68: L679
    g(
        &[r"/(kin\.[onetw]{3})/i"],
        &[
            replace(MODEL, r"/\./g", " "),
            fixed(VENDOR, "Microsoft"),
            fixed(TYPE, "mobile"),
        ],
    ),
    // 69
    g(
        &[r"/droid.+; ([c6]+|et5[16]|mc[239][23]x?|vc8[03]x?)\)/i"],
        &[cap(MODEL), fixed(VENDOR, "Zebra"), fixed(TYPE, "tablet")],
    ),
    // 70: L683
    g(
        &[r"/droid.+; (ec30|ps20|tc[2-8]\d[kx])\)/i"],
        &[cap(MODEL), fixed(VENDOR, "Zebra"), fixed(TYPE, "mobile")],
    ),
    // 71: L690
    g(&[r"/smart-tv.+(samsung)/i"], &[cap(VENDOR), SMARTTV]),
    // 72: L692
    g(
        &[r"/hbbtv.+maple;(\d+)/i"],
        &[
            replace(MODEL, "/^/", "SmartTV"),
            fixed(VENDOR, "Samsung"),
            SMARTTV,
        ],
    ),
    // 73
    g(
        &[r"/netcast.+\((lg)e?, ([-\w]+)/i"],
        &[cap(VENDOR), cap(MODEL), SMARTTV],
    ),
    // 74: L694
    g(
        &[r"/(nux; netcast.+smarttv|lg (netcast\.tv-201\d|android tv))/i"],
        &[fixed(VENDOR, "LG"), SMARTTV],
    ),
    // 75: L696
    g(
        &[r"/(apple) ?tv/i"],
        &[cap(VENDOR), fixed(MODEL, "Apple TV"), SMARTTV],
    ),
    // 76
    g(
        &[r"/crkey.*devicetype\/chromecast/i"],
        &[
            fixed(MODEL, "Chromecast Third Generation"),
            fixed(VENDOR, "Google"),
            SMARTTV,
        ],
    ),
    // 77
    g(
        &[r"/crkey.*devicetype\/([^/]*)/i"],
        &[
            replace(MODEL, "/^/", "Chromecast "),
            fixed(VENDOR, "Google"),
            SMARTTV,
        ],
    ),
    // 78
    g(
        &[r"/fuchsia.*crkey/i"],
        &[
            fixed(MODEL, "Chromecast Nest Hub"),
            fixed(VENDOR, "Google"),
            SMARTTV,
        ],
    ),
    // 79: L698
    g(
        &[r"/crkey/i"],
        &[fixed(MODEL, "Chromecast"), fixed(VENDOR, "Google"), SMARTTV],
    ),
    // 80: L700
    g(
        &[r"/droid.+aft(\w+)( bui|\))/i"],
        &[cap(MODEL), fixed(VENDOR, "Amazon"), SMARTTV],
    ),
    // 81: L702
    g(
        &[r"/(shield \w+ tv)/i"],
        &[cap(MODEL), fixed(VENDOR, "Nvidia"), SMARTTV],
    ),
    // 82: L704, L705
    g(
        &[r"/\(dtv[\);].+(aquos)/i", r"/(aquos-tv[\w ]+)\)/i"],
        &[cap(MODEL), fixed(VENDOR, "Sharp"), SMARTTV],
    ),
    // 83: L707
    g(
        &[r"/(bravia[\w ]+)( bui|\))/i"],
        &[cap(MODEL), fixed(VENDOR, "Sony"), SMARTTV],
    ),
    // 84: L709
    g(
        &[r"/(mi(tv|box)-?\w+) bui/i"],
        &[cap(MODEL), fixed(VENDOR, "Xiaomi"), SMARTTV],
    ),
    // 85
    g(
        &[r"/(vizio)(?: |.+model\/)(\w+-\w+)/i"],
        &[cap(VENDOR), cap(MODEL), SMARTTV],
    ),
    // 86: L711
    g(
        &[r"/Hbbtv.*(technisat) (.*);/i"],
        &[cap(VENDOR), cap(MODEL), SMARTTV],
    ),
    // 87: L713
    g(
        &[r"/\b(roku)[\dx]*[\)\/]((?:dvp-)?[\d\.]*)/i"],
        &[call(VENDOR, Func::Trim), call(MODEL, Func::Trim), SMARTTV],
    ),
    // 88: L714
    g(
        &[r"/hbbtv\/\d+\.\d+\.\d+ +\([\w\+ ]*; *([\w\d][^;]*);([^;]*)/i"],
        &[
            call(VENDOR, Func::HbbtvVendor),
            call(MODEL, Func::Trim),
            SMARTTV,
        ],
    ),
    // 89
    g(
        &[r"/(steam deck)/i"],
        &[cap(MODEL), fixed(VENDOR, "Valve"), fixed(TYPE, "console")],
    ),
    // 90
    g(
        &[r"/(retroid) (pocket [^\)]+)/i"],
        &[cap(VENDOR), cap(MODEL), fixed(TYPE, "console")],
    ),
    // 91
    g(
        &[r"/droid.+; (gr0006)(?: bui|\))/i"],
        &[
            cap(MODEL),
            fixed(VENDOR, "Logitech"),
            fixed(TYPE, "console"),
        ],
    ),
    // 92: L726, new
    g(
        &[r"/(ouya)/i", r"/(nintendo) (\w+)/i"],
        &[cap(VENDOR), cap(MODEL), fixed(TYPE, "console")],
    ),
];
