//! Device rows 1-30 of spec 06 §2. `L<n>` cites the regex on line n of ua-parser-js 1.0.42
//! `src/ua-parser.js` (MIT, Copyright © 2012-2025 Faisal Salman), copied unchanged.

use crate::reference::dsl::*;

/// 1.0.42 L468: the OPPO tablet vendor map.
static OPPO_TABLET_VENDOR: StrMap = StrMap {
    entries: &[("OnePlus", &["304", "403", "203"])],
    fallback: Some("OPPO"),
};

pub(crate) static GROUPS: &[Group] = &[
    // 1: L415
    g(
        &[r"/\b(sch-i[89]0\d|shw-m380s|sm-[ptx]\w{2,4}|gt-[pn]\d{2,4}|sgh-t8[56]9|nexus 10)/i"],
        &[cap(MODEL), fixed(VENDOR, "Samsung"), fixed(TYPE, "tablet")],
    ),
    // 2: L417, L418, L419
    g(
        &[
            r"/\b((?:s[cgp]h|gt|sm)-(?![lr])\w+|sc[g-]?[\d]+a?|galaxy nexus)/i",
            r"/samsung[- ]((?!sm-[lr])[-\w]+)/i",
            r"/sec-(sgh\w+)/i",
        ],
        &[cap(MODEL), fixed(VENDOR, "Samsung"), fixed(TYPE, "mobile")],
    ),
    // 3
    g(
        &[r"/(?:\/|\()(ip(?:hone|od)[\w, ]*)(?:\/|;|\))/i"],
        &[cap(MODEL), fixed(VENDOR, "Apple"), fixed(TYPE, "mobile")],
    ),
    // 4: new, new, L427
    g(
        &[
            r"/\b(ipad)[\d,]*[; ].+?(?:ios|ipados|mac os)/i",
            r"/apple\w+\/.+\((ipad)/i",
            r"/\b(ipad)\d\d?,\d\d?[;\]].+ios/i",
        ],
        &[cap(MODEL), fixed(VENDOR, "Apple"), fixed(TYPE, "tablet")],
    ),
    // 5: L429
    g(&[r"/(macintosh);/i"], &[cap(MODEL), fixed(VENDOR, "Apple")]),
    // 6: L433
    g(
        &[r"/\b(sh-?[altvz]?\d\d[a-ekm]?)/i"],
        &[cap(MODEL), fixed(VENDOR, "Sharp"), fixed(TYPE, "mobile")],
    ),
    // 7: L437
    g(
        &[
            r"/\b((?:brt|eln|hey2?|gdi|jdn)-a?[lnw]09|(?:ag[rm]3?|jdn2|kob2)-a?[lw]0[09]hn)(?: bui|\)|;)/i",
        ],
        &[cap(MODEL), fixed(VENDOR, "Honor"), fixed(TYPE, "tablet")],
    ),
    // 8: L439
    g(
        &[r"/honor([-\w ]+)[;\)]/i"],
        &[cap(MODEL), fixed(VENDOR, "Honor"), fixed(TYPE, "mobile")],
    ),
    // 9: L443
    g(
        &[
            r"/\b((?:ag[rs][2356]?k?|bah[234]?|bg[2o]|bt[kv]|cmr|cpn|db[ry]2?|jdn2|got|kob2?k?|mon|pce|scm|sht?|[tw]gr|vrd)-[ad]?[lw][0125][09]b?|605hw|bg2-u03|(?:gem|fdr|m2|ple|t1)-[7a]0[1-4][lu]|t1-a2[13][lw]|mediapad[\w\. ]*(?= bui|\)))\b(?!.+d\/s)/i",
        ],
        &[cap(MODEL), fixed(VENDOR, "Huawei"), fixed(TYPE, "tablet")],
    ),
    // 10
    g(
        &[
            r"/(?:huawei) ?([-\w ]+)[;\)]/i",
            r"/\b(nexus 6p|\w{2,4}e?-[atu]?[ln][\dx][012359c][adnt]?)\b(?!.+d\/s)/i",
        ],
        &[cap(MODEL), fixed(VENDOR, "Huawei"), fixed(TYPE, "mobile")],
    ),
    // 11: L450, new
    g(
        &[
            r"/oid[^\)]+; (2[\dbc]{4}(182|283|rp\w{2})[cgl]|m2105k81a?c)(?: bui|\))/i",
            r"/\b(?:xiao)?((?:red)?mi[-_ ]?pad[\w- ]*)(?: bui|\))/i",
        ],
        &[
            replace(MODEL, "/_/g", " "),
            fixed(VENDOR, "Xiaomi"),
            fixed(TYPE, "tablet"),
        ],
    ),
    // 12: new, new, L455, L456, new, new, new, L460
    g(
        &[
            r"/droid.+; (poco[\w ]+)(?: bui|\))/i",
            r"/\b(m2\d{3}j\d\d[a-z]{2})(?: bui|\))/i",
            r"/\b; (\w+) build\/hm\1/i",
            r"/\b(hm[-_ ]?note?[_ ]?(?:\d\w)?) bui/i",
            r"/droid.+; (redmi[\-_ ]?(?:note|k)?[\w_ ]+)(?: bui|\))/i",
            r"/oid[^\)]+; (m?[12]\d[01]\d\w{3,6})( bui|; wv|\))/i",
            r"/\b(mi[-_ ]?(?:a\d|one|one[_ ]plus|note lte|max|cc|note)?[_ ]?(?:\d{0,2}\w?)[_ ]?(?:plus|se|lite|pro)?(?: 5g)?)(?: bui|\))/i",
            r"/ ([\w ]+) miui\/v?\d/i",
        ],
        &[
            replace(MODEL, "/_/g", " "),
            fixed(VENDOR, "Xiaomi"),
            fixed(TYPE, "mobile"),
        ],
    ),
    // 13: new, L522
    g(
        &[
            r"/droid.+; ((?:ac|be|in|kb)20[0-2]\d|(?:de|dn|eb|le|mt)21[0-2]\d|(?:gm|hd)19[0-2]\d|ne22[0-2]\d|p[g-l]\w110|cph2[3-6]\d[13579])\b/i",
            r"/(?:one)?(?:plus)? (a\d0\d\d)(?: b|\))/i",
        ],
        &[cap(MODEL), fixed(VENDOR, "OnePlus"), fixed(TYPE, "mobile")],
    ),
    // 14: L464, L465
    g(
        &[
            r"/; (\w+) bui.+ oppo/i",
            r"/\b(cph[12]\d{3}|p(?:af|c[al]|d\w|e[ar])[mt]\d0|x9007|a101op)\b/i",
        ],
        &[cap(MODEL), fixed(VENDOR, "OPPO"), fixed(TYPE, "mobile")],
    ),
    // 15: L467
    g(
        &[r"/\b(opd2(\d{3}a?))(?: bui|\))/i"],
        &[
            cap(MODEL),
            map(VENDOR, Func::StrMap(&OPPO_TABLET_VENDOR)),
            fixed(TYPE, "tablet"),
        ],
    ),
    // 16
    g(
        &[r"/(vivo (?:5|s|x)[\w\+ ]*?)(?: bui|\))/i"],
        &[cap(MODEL), fixed(VENDOR, "BLU"), fixed(TYPE, "mobile")],
    ),
    // 17: L471, L472
    g(
        &[
            r"/vivo (\w+)(?: bui|\))/i",
            r"/\b(v[12]\d{3}\w?[at])(?: bui|;)/i",
        ],
        &[cap(MODEL), fixed(VENDOR, "Vivo"), fixed(TYPE, "mobile")],
    ),
    // 18: L476
    g(
        &[r"/\b(rmx[1-3]\d{3})(?: bui|;|\))/i"],
        &[cap(MODEL), fixed(VENDOR, "Realme"), fixed(TYPE, "mobile")],
    ),
    // 19: L496, L497
    g(
        &[
            r"/(ideatab[-\w ]+|602lv|d-42a|a101lv|a2109a|a3500-hv|s[56]000|pb-6505[my]|tb-?x?\d{3,4}(?:f[cu]|xu|[av])|yt\d?-[jx]?\d+[lfmx])( bui|;|\)|\/)/i",
            r"/lenovo ?(b[68]0[08]0-?[hf]?|tab(?:[\w- ]+?)|tb[\w-]{6,7})( bui|;|\)|\/)/i",
        ],
        &[cap(MODEL), fixed(VENDOR, "Lenovo"), fixed(TYPE, "tablet")],
    ),
    // 20
    g(
        &[r"/lenovo[-_ ]?([-\w ]+?)(?: bui|\)|\/)/i"],
        &[cap(MODEL), fixed(VENDOR, "Lenovo"), fixed(TYPE, "mobile")],
    ),
    // 21: L480, new, new
    g(
        &[
            r"/\b(milestone|droid(?:[2-4x]| (?:bionic|x2|pro|razr))?:?( 4g)?)\b[\w ]+build\//i",
            r"/\bmot(?:orola)?[- ]([\w ]+?)(?: bui|\))/i",
            r"/((?:moto(?! 360)[-\w\(\) ]+|xt\d{3,4}[cgkosw\+]?[-\d]*|nexus 6)(?= bui|\)))/i",
        ],
        &[cap(MODEL), fixed(VENDOR, "Motorola"), fixed(TYPE, "mobile")],
    ),
    // 22: L484
    g(
        &[r"/\b(mz60\d|xoom[2 ]{0,2}) build\//i"],
        &[cap(MODEL), fixed(VENDOR, "Motorola"), fixed(TYPE, "tablet")],
    ),
    // 23: L488
    g(
        &[r"/((?=lg)?[vl]k\-?\d{3}) bui| 3\.[-\w; ]{10}lg?-([06cv9]{3,4})/i"],
        &[cap(MODEL), fixed(VENDOR, "LG"), fixed(TYPE, "tablet")],
    ),
    // 24: L490, new, L492
    g(
        &[
            r"/(lm(?:-?f100[nv]?|-[\w\.]+)(?= bui|\))|nexus [45])/i",
            r"/\blg[-e;\/ ]+(?!.*(?:browser|netcast|android tv|watch|webos))(\w+)/i",
            r"/\blg-?([\d\w]+) bui/i",
        ],
        &[cap(MODEL), fixed(VENDOR, "LG"), fixed(TYPE, "mobile")],
    ),
    // 25: L501
    g(
        &[r"/(nokia) (t[12][01])/i"],
        &[cap(VENDOR), cap(MODEL), fixed(TYPE, "tablet")],
    ),
    // 26: L503, new
    g(
        &[
            r"/(?:maemo|nokia).*(n900|lumia \d+|rm-\d+)/i",
            r"/nokia[-_ ]?(([-\w\. ]*?))(?: bui|[;\)\/])/i",
        ],
        &[
            replace(MODEL, "/_/g", " "),
            fixed(TYPE, "mobile"),
            fixed(VENDOR, "Nokia"),
        ],
    ),
    // 27: L508
    g(
        &[r"/(pixel (c|tablet))\b/i"],
        &[cap(MODEL), fixed(VENDOR, "Google"), fixed(TYPE, "tablet")],
    ),
    // 28
    g(
        &[r"/google (pixelbook(?: go)?)/i"],
        &[cap(MODEL), fixed(VENDOR, "Google")],
    ),
    // 29
    g(
        &[
            r"/droid.+; (?:google )?(pixel(?: \d+a?)?(?: pro)?(?: xl)?(?: fold)?)(?: bui|\))/i",
            r"/droid.+; (g(?:c15s|d1yq|ec77|e2ae|gh2x|kv4x|pj41|p4bc|r83y|tt9q|ur25|wvk6|011a|013a|020[aem]|025[jn]|1b60|1f8f|2ybb|4s1m|5nz6|576d|8hhn|8vou))(?: bui|\))/i",
        ],
        &[cap(MODEL), fixed(VENDOR, "Google"), fixed(TYPE, "mobile")],
    ),
    // 30
    g(
        &[
            r"/droid.+; (a?\d[0-2]{2}so|[c-g]\d{4}|so[-gl]\w+|xq-\w\w\d\d)(?= bui|\).+chrome\/(?![1-6]{0,1}\d\.))/i",
        ],
        &[cap(MODEL), fixed(VENDOR, "Sony"), fixed(TYPE, "mobile")],
    ),
];
