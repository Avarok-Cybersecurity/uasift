//! Device rows 93-119 of spec 06 §2. `L<n>` cites the regex on line n of ua-parser-js 1.0.42
//! `src/ua-parser.js` (MIT, Copyright © 2012-2025 Faisal Salman), copied unchanged.

use crate::reference::dsl::*;

const CONSOLE: Prop = fixed(TYPE, "console");
const WEARABLE: Prop = fixed(TYPE, "wearable");
const XR: Prop = fixed(TYPE, "xr");
const EMBEDDED: Prop = fixed(TYPE, "embedded");

pub(crate) static GROUPS: &[Group] = &[
    // 93: L729
    g(
        &[r"/droid.+; (shield)( bui|\))/i"],
        &[cap(MODEL), fixed(VENDOR, "Nvidia"), CONSOLE],
    ),
    // 94: L731
    g(
        &[r"/(playstation \w+)/i"],
        &[cap(MODEL), fixed(VENDOR, "Sony"), CONSOLE],
    ),
    // 95: L733
    g(
        &[r"/\b(xbox(?: one)?(?!; xbox))[\); ]/i"],
        &[cap(MODEL), fixed(VENDOR, "Microsoft"), CONSOLE],
    ),
    // 96: L751
    g(
        &[r"/(moto 360)/i"],
        &[cap(MODEL), fixed(VENDOR, "Motorola"), WEARABLE],
    ),
    // 97: L753
    g(
        &[r"/(smartwatch 3)/i"],
        &[cap(MODEL), fixed(VENDOR, "Sony"), WEARABLE],
    ),
    // 98: L755
    g(
        &[r"/(g watch r)/i"],
        &[cap(MODEL), fixed(VENDOR, "LG"), WEARABLE],
    ),
    // 99: L757
    g(
        &[r"/droid.+; (wt63?0{2,3})\)/i"],
        &[cap(MODEL), fixed(VENDOR, "Zebra"), WEARABLE],
    ),
    // 100
    g(&[r"/(pico) ([\w ]+?) os/i"], &[cap(VENDOR), cap(MODEL), XR]),
    // 101: L764
    g(
        &[r"/droid.+; (glass) \d/i"],
        &[cap(MODEL), fixed(VENDOR, "Google"), XR],
    ),
    // 102
    g(
        &[r"/(quest(?: \d\w*| pro|s)?).*vr/i"],
        &[cap(MODEL), fixed(VENDOR, "Facebook"), XR],
    ),
    // 103
    g(&[r"/mobile vr; rv.+firefox/i"], &[XR]),
    // 104
    g(
        &[r"/droid.+; ([\w- ]+) (?:android[- ]?tv|google[- ]?tv|smart[- ]?tv)/i"],
        &[cap(MODEL), fixed(TYPE, "smarttv")],
    ),
    // 105
    g(
        &[r"/\b(android[- ]?tv|smart[- ]?tv|opera tv|tv; rv:|large screen[\w ]+safari)\b/i"],
        &[fixed(TYPE, "smarttv")],
    ),
    // 106: L740
    g(
        &[r"/\b(sm-[lr]\d\d[0156][fnuw]?s?|gear live)\b/i"],
        &[cap(MODEL), fixed(VENDOR, "Samsung"), WEARABLE],
    ),
    // 107: L742, L743
    g(
        &[
            r"/((pebble))app/i",
            r"/(asus|google|lg|oppo) ((pixel |zen)?watch[\w ]*)( bui|\))/i",
        ],
        &[cap(VENDOR), cap(MODEL), WEARABLE],
    ),
    // 108: L745
    g(
        &[r"/(ow(?:19|20)?we?[1-3]{1,3})/i"],
        &[cap(MODEL), fixed(VENDOR, "OPPO"), WEARABLE],
    ),
    // 109: L747
    g(
        &[r"/(watch)(?: ?os[,\/]|\d,\d\/)[\d\.]+/i"],
        &[cap(MODEL), fixed(VENDOR, "Apple"), WEARABLE],
    ),
    // 110: L749
    g(
        &[r"/(opwwe\d{3})/i"],
        &[cap(MODEL), fixed(VENDOR, "OnePlus"), WEARABLE],
    ),
    // 111: L775
    g(
        &[r"/(tesla)(?: qtcarbrowser|\/[-\w\.]+)/i"],
        &[cap(VENDOR), EMBEDDED],
    ),
    // 112: L777
    g(
        &[r"/(aeobc)\b/i"],
        &[cap(MODEL), fixed(VENDOR, "Amazon"), EMBEDDED],
    ),
    // 113: L779
    g(
        &[r"/(homepod).+mac os/i"],
        &[cap(MODEL), fixed(VENDOR, "Apple"), EMBEDDED],
    ),
    // 114: L781
    g(&[r"/windows iot/i"], &[EMBEDDED]),
    // 115
    g(
        &[r"/droid .+?; ([^;]+?)(?: bui|; wv\)|\) applew).+?mobile safari/i"],
        &[cap(MODEL), fixed(TYPE, "mobile")],
    ),
    // 116
    g(
        &[r"/droid .+?; ([^;]+?)(?: bui|\) applew).+?\d safari/i"],
        &[cap(MODEL), fixed(TYPE, "tablet")],
    ),
    // 117: L792
    g(
        &[r"/\b((tablet|tab)[;\/]|focus\/\d(?!.+mobile))/i"],
        &[fixed(TYPE, "tablet")],
    ),
    // 118: L794
    g(
        &[r"/(phone|mobile(?:[;\/]| [ \w\/\.]*safari)|pda(?=.+windows ce))/i"],
        &[fixed(TYPE, "mobile")],
    ),
    // 119: L796
    g(
        &[r"/droid .+?; ([\w\. -]+)( bui|\))/i"],
        &[cap(MODEL), fixed(VENDOR, "Generic")],
    ),
];
