//! The ExtraDevices extension (spec 02 §5.2, §6): the ExtraDevices object of ua-parser-js
//! 2.0.0-alpha.3 `src/extensions/ua-parser-extensions.js` L44-L118 (MIT, Copyright Faisal
//! Salman) without the Zeki group.

use crate::reference::dsl::*;

pub(crate) static EXTRA_DEVICES: &[Group] = &[
    // 1
    g(
        &[
            r"/(nook)[\w ]+build\/(\w+)/i",
            r"/(dell) (strea[kpr\d ]*[\dko])/i",
            r"/(le[- ]+pan)[- ]+(\w{1,9}) bui/i",
            r"/(trinity)[- ]*(t\d{3}) bui/i",
            r"/(gigaset)[- ]+(q\w{1,9}) bui/i",
            r"/(vodafone) ([\w ]+)(?:\)| bui)/i",
        ],
        &[cap(VENDOR), cap(MODEL), fixed(TYPE, "tablet")],
    ),
    // 2
    g(
        &[r"/(u304aa)/i"],
        &[cap(MODEL), fixed(VENDOR, "AT&T"), fixed(TYPE, "mobile")],
    ),
    // 3
    g(
        &[r"/\bsie-(\w*)/i"],
        &[cap(MODEL), fixed(VENDOR, "Siemens"), fixed(TYPE, "mobile")],
    ),
    // 4
    g(
        &[r"/\b(rct\w+) b/i"],
        &[cap(MODEL), fixed(VENDOR, "RCA"), fixed(TYPE, "tablet")],
    ),
    // 5
    g(
        &[r"/\b(venue[\d ]{2,7}) b/i"],
        &[cap(MODEL), fixed(VENDOR, "Dell"), fixed(TYPE, "tablet")],
    ),
    // 6
    g(
        &[r"/\b(q(?:mv|ta)\w+) b/i"],
        &[cap(MODEL), fixed(VENDOR, "Verizon"), fixed(TYPE, "tablet")],
    ),
    // 7
    g(
        &[r"/\b(?:barnes[& ]+noble |bn[rt])([\w\+ ]*) b/i"],
        &[
            cap(MODEL),
            fixed(VENDOR, "Barnes & Noble"),
            fixed(TYPE, "tablet"),
        ],
    ),
    // 8
    g(
        &[r"/\b(tm\d{3}\w+) b/i"],
        &[cap(MODEL), fixed(VENDOR, "NuVision"), fixed(TYPE, "tablet")],
    ),
    // 9
    g(
        &[r"/\b(k88) b/i"],
        &[cap(MODEL), fixed(VENDOR, "ZTE"), fixed(TYPE, "tablet")],
    ),
    // 10
    g(
        &[r"/\b(nx\d{3}j) b/i"],
        &[cap(MODEL), fixed(VENDOR, "ZTE"), fixed(TYPE, "mobile")],
    ),
    // 11
    g(
        &[r"/\b(gen\d{3}) b.+49h/i"],
        &[cap(MODEL), fixed(VENDOR, "Swiss"), fixed(TYPE, "mobile")],
    ),
    // 12
    g(
        &[r"/\b(zur\d{3}) b/i"],
        &[cap(MODEL), fixed(VENDOR, "Swiss"), fixed(TYPE, "tablet")],
    ),
    // 13
    g(
        &[
            r"/\b([yr]\d{2}) b/i",
            r"/\b(?:dragon[- ]+touch |dt)(\w{5}) b/i",
        ],
        &[
            cap(MODEL),
            fixed(VENDOR, "Dragon Touch"),
            fixed(TYPE, "tablet"),
        ],
    ),
    // 14
    g(
        &[r"/\b(ns-?\w{0,9}) b/i"],
        &[cap(MODEL), fixed(VENDOR, "Insignia"), fixed(TYPE, "tablet")],
    ),
    // 15
    g(
        &[r"/\b((nxa|next)-?\w{0,9}) b/i"],
        &[cap(MODEL), fixed(VENDOR, "NextBook"), fixed(TYPE, "tablet")],
    ),
    // 16
    g(
        &[r"/\b(xtreme\_)?(v(1[045]|2[015]|[3469]0|7[05])) b/i"],
        &[fixed(VENDOR, "Voice"), cap(MODEL), fixed(TYPE, "mobile")],
    ),
    // 17
    g(
        &[r"/\b(lvtel\-)?(v1[12]) b/i"],
        &[fixed(VENDOR, "LvTel"), cap(MODEL), fixed(TYPE, "mobile")],
    ),
    // 18
    g(
        &[r"/\b(ph-1) /i"],
        &[
            cap(MODEL),
            fixed(VENDOR, "Essential"),
            fixed(TYPE, "mobile"),
        ],
    ),
    // 19
    g(
        &[r"/\b(v(100md|700na|7011|917g).*\b) b/i"],
        &[cap(MODEL), fixed(VENDOR, "Envizen"), fixed(TYPE, "tablet")],
    ),
    // 20
    g(
        &[r"/\b(trio[-\w\. ]+) b/i"],
        &[
            cap(MODEL),
            fixed(VENDOR, "MachSpeed"),
            fixed(TYPE, "tablet"),
        ],
    ),
    // 21
    g(
        &[r"/\btu_(1491) b/i"],
        &[cap(MODEL), fixed(VENDOR, "Rotor"), fixed(TYPE, "tablet")],
    ),
];
