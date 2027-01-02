//! Device rows 31-62 of spec 06 §2. `L<n>` cites the regex on line n of ua-parser-js 1.0.42
//! `src/ua-parser.js` (MIT, Copyright © 2012-2025 Faisal Salman), copied unchanged.

use crate::reference::dsl::*;

/// 1.0.42 L562: the itel type map.
static ITEL_TYPE: StrMap = StrMap {
    entries: &[("tablet", &["p10001l", "w7001"])],
    fallback: Some("mobile"),
};

const VMM: &[Prop] = &[cap(VENDOR), cap(MODEL), fixed(TYPE, "mobile")];

pub(crate) static GROUPS: &[Group] = &[
    // 31: L516, L517
    g(
        &[r"/sony tablet [ps]/i", r"/\b(?:sony)?sgp\w+(?: bui|\))/i"],
        &[
            fixed(MODEL, "Xperia Tablet"),
            fixed(VENDOR, "Sony"),
            fixed(TYPE, "tablet"),
        ],
    ),
    // 32: L526, L527, L528
    g(
        &[
            r"/(alexa)webm/i",
            r"/(kf[a-z]{2}wi|aeo(?!bc)\w\w)( bui|\))/i",
            r"/(kf[a-z]+)( bui|\)).+silk\//i",
        ],
        &[cap(MODEL), fixed(VENDOR, "Amazon"), fixed(TYPE, "tablet")],
    ),
    // 33: L530
    g(
        &[r"/((?:sd|kf)[0349hijorstuw]+)( bui|\)).+silk\//i"],
        &[
            replace(MODEL, "/(.+)/g", "Fire Phone $1"),
            fixed(VENDOR, "Amazon"),
            fixed(TYPE, "mobile"),
        ],
    ),
    // 34: L534
    g(
        &[r"/(playbook);[-\w\),; ]+(rim)/i"],
        &[cap(MODEL), cap(VENDOR), fixed(TYPE, "tablet")],
    ),
    // 35: L536, new
    g(
        &[
            r"/\b((?:bb[a-f]|st[hv])100-\d)/i",
            r"/(?:blackberry|\(bb10;) (\w+)/i",
        ],
        &[
            cap(MODEL),
            fixed(VENDOR, "BlackBerry"),
            fixed(TYPE, "mobile"),
        ],
    ),
    // 36: L541
    g(
        &[r"/(?:\b|asus_)(transfo[prime ]{4,10} \w+|eeepc|slider \w+|nexus 7|padfone|p00[cj])/i"],
        &[cap(MODEL), fixed(VENDOR, "ASUS"), fixed(TYPE, "tablet")],
    ),
    // 37: L543
    g(
        &[r"/ (z[bes]6[027][012][km][ls]|zenfone \d\w?)\b/i"],
        &[cap(MODEL), fixed(VENDOR, "ASUS"), fixed(TYPE, "mobile")],
    ),
    // 38: L547
    g(
        &[r"/(nexus 9)/i"],
        &[cap(MODEL), fixed(VENDOR, "HTC"), fixed(TYPE, "tablet")],
    ),
    // 39: L549, L552, L553
    g(
        &[
            r"/(htc)[-;_ ]{1,2}([\w ]+(?=\)| bui)|\w+)/i",
            r"/(zte)[- ]([\w ]+?)(?: bui|\/|\))/i",
            r"/(alcatel|geeksphone|nexian|panasonic(?!(?:;|\.))|sony(?!-bra))[-_ ]?([-\w]*)/i",
        ],
        &[
            cap(VENDOR),
            replace(MODEL, "/_/g", " "),
            fixed(TYPE, "mobile"),
        ],
    ),
    // 40
    g(
        &[
            r"/droid [\w\.]+; ((?:8[14]9[16]|9(?:0(?:48|60|8[01])|1(?:3[27]|66)|2(?:6[69]|9[56])|466))[gqswx])(?:_\w{2,3})?(\)| bui)/i",
        ],
        &[cap(MODEL), fixed(VENDOR, "TCL"), fixed(TYPE, "tablet")],
    ),
    // 41
    g(
        &[
            r"/droid [\w\.]+; ((?:T430W|T431A|T431D|T431E|T431P|T431Q|T431U|T506D|T507A|T507D|T507J|T507U|T610K|T612B|T671E|T671F|T671H|T671O|T676H|T676J|T676K|T766A|T766H|T766J|T766U|T767H|T767W|T770B|T770H|T771H|T771K|T773O|T774B|T774H|T775B|T775H|T776H|T776O|T779W|T781|T781H|T781K|T781S|T782H|T790B|T790H|T790S|T790Y|T799B|T810H|T810S|T609DL|4187D|4188V|5087Z|5102L|6102D|6102H|6125A|6125D|6125F|6125H|6127A|6127I|6156D|6156H|6159K|6165A|6165H))(?:_\w{2,3})?(\)| bui)/i",
        ],
        &[cap(MODEL), fixed(VENDOR, "TCL"), fixed(TYPE, "mobile")],
    ),
    // 42: L561
    g(
        &[r"/(itel) ((\w+))/i"],
        &[
            call(VENDOR, Func::Lower),
            cap(MODEL),
            map(TYPE, Func::StrMap(&ITEL_TYPE)),
        ],
    ),
    // 43
    g(
        &[r"/droid.+; ([ab][1-7]-?[0178a]\d\d?)(?: bui|\))/i"],
        &[cap(MODEL), fixed(VENDOR, "Acer"), fixed(TYPE, "tablet")],
    ),
    // 44: L569, L570
    g(
        &[r"/droid.+; (m[1-5] note) bui/i", r"/\bmz-([-\w]{2,})/i"],
        &[cap(MODEL), fixed(VENDOR, "Meizu"), fixed(TYPE, "mobile")],
    ),
    // 45: L574
    g(
        &[r"/; ((?:power )?armor(?:[\w ]{0,8}))(?: bui|\))/i"],
        &[cap(MODEL), fixed(VENDOR, "Ulefone"), fixed(TYPE, "mobile")],
    ),
    // 46: L578, L579
    g(
        &[
            r"/; (energy ?\w+)(?: bui|\))/i",
            r"/; energizer ([\w ]+)(?: bui|\))/i",
        ],
        &[
            cap(MODEL),
            fixed(VENDOR, "Energizer"),
            fixed(TYPE, "mobile"),
        ],
    ),
    // 47: L583, L584
    g(
        &[
            r"/; cat (b35);/i",
            r"/; (b15q?|s22 flip|s48c|s62 pro)(?: bui|\))/i",
        ],
        &[cap(MODEL), fixed(VENDOR, "Cat"), fixed(TYPE, "mobile")],
    ),
    // 48: L588
    g(
        &[r"/((?:new )?andromax[\w- ]+)(?: bui|\))/i"],
        &[
            cap(MODEL),
            fixed(VENDOR, "Smartfren"),
            fixed(TYPE, "mobile"),
        ],
    ),
    // 49
    g(
        &[r"/droid.+; (a(?:015|059|06[35]|142)p?)/i"],
        &[cap(MODEL), fixed(VENDOR, "Nothing"), fixed(TYPE, "mobile")],
    ),
    // 50: L596, L597
    g(
        &[
            r"/; (x67 5g|tikeasy \w+|ac[1789]\d\w+)( b|\))/i",
            r"/archos ?(5|gamepad2?|([\w ]*[t1789]|hello) ?\d[\w ]*)( b|\))/i",
        ],
        &[cap(MODEL), fixed(VENDOR, "Archos"), fixed(TYPE, "tablet")],
    ),
    // 51: L599, L600
    g(
        &[
            r"/archos ([\w ]+)( b|\))/i",
            r"/; (ac[3-6]\d\w{2,8})( b|\))/i",
        ],
        &[cap(MODEL), fixed(VENDOR, "Archos"), fixed(TYPE, "mobile")],
    ),
    // 52: L604, L605
    g(
        &[r"/(imo) (tab \w+)/i", r"/(infinix) (x1101b?)/i"],
        &[cap(VENDOR), cap(MODEL), fixed(TYPE, "tablet")],
    ),
    // 53
    g(
        &[
            r"/; (blu|coolpad|cubot|hmd|imo|infinix|lava|oneplus|tcl|wiko)[_ ]([-\w\+ ]+?)(?: bui|\))/i",
        ],
        VMM,
    ),
    // 54
    g(
        &[r"/(blackview) ([\w ]+)(?: bui|\))/i"],
        &[
            fixed(VENDOR, "Blackview"),
            cap(MODEL),
            fixed(TYPE, "mobile"),
        ],
    ),
    // 55
    g(
        &[r"/; (bv\d{4,}[-\w ]*|a200 pro)(?: bui|\))/i"],
        &[
            cap(MODEL),
            fixed(VENDOR, "Blackview"),
            fixed(TYPE, "mobile"),
        ],
    ),
    // 56
    g(
        &[r"/(revvl[\w\+ ]*tab[\w\+ ]*)(?: bui|\))/i"],
        &[cap(MODEL), fixed(VENDOR, "T-Mobile"), fixed(TYPE, "tablet")],
    ),
    // 57
    g(
        &[r"/(revvl[\w\+ ]+|tmrv\d*[45]g)(?: bui|\))/i"],
        &[cap(MODEL), fixed(VENDOR, "T-Mobile"), fixed(TYPE, "mobile")],
    ),
    // 58
    g(&[r"/(hisense) ([ehv][\w ]+)\)/i"], VMM),
    // 59
    g(&[r"/droid[^;]*; (philips) ([svwx]\d{3,4}x?)/i"], VMM),
    // 60
    g(
        &[r"/(tecno) (p70[123]|p904|[tx]1101)/i"],
        &[cap(VENDOR), cap(MODEL), fixed(TYPE, "tablet")],
    ),
    // 61
    g(
        &[r"/; (n159v)/i"],
        &[cap(MODEL), fixed(VENDOR, "HMD"), fixed(TYPE, "mobile")],
    ),
    // 62: new, L611, L612, L614
    g(
        &[
            r"/(blackberry|benq|palm(?=\-)|sonyericsson|acer|asus(?! zenw)|dell|jolla|meizu|motorola|polytron|tecno|micromax|advan)[-_ ]?([-\w]*)/i",
            r"/(hp) ([\w ]+\w)/i",
            r"/(microsoft); (lumia[\w ]+)/i",
            r"/(oppo) ?([\w ]+) bui/i",
        ],
        VMM,
    ),
];
