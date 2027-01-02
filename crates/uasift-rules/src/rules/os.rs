//! OS rows of spec 05 §2. `L<n>` cites the regex on line n of ua-parser-js 1.0.42
//! `src/ua-parser.js` (MIT, Copyright © 2012-2025 Faisal Salman), copied unchanged.

use crate::reference::dsl::*;

/// 1.0.42 `windowsVersionMap`, in JavaScript enumeration order (integer-like keys first).
static WINDOWS_VERSION_MAP: StrMap = StrMap {
    entries: &[
        ("7", &["NT 6.1"]),
        ("8", &["NT 6.2"]),
        ("10", &["NT 6.4", "NT 10.0"]),
        ("2000", &["NT 5.0"]),
        ("ME", &["4.90"]),
        ("NT 3.11", &["NT3.51"]),
        ("NT 4.0", &["NT4.0"]),
        ("XP", &["NT 5.1", "NT 5.2"]),
        ("Vista", &["NT 6.0"]),
        ("8.1", &["NT 6.3"]),
        ("RT", &["ARM"]),
    ],
    fallback: None,
};

const NV: &[Prop] = &[cap(NAME), cap(VERSION)];

pub(crate) static GROUPS: &[Group] = &[
    // 1: L829
    g(&[r"/microsoft (windows) (vista|xp)/i"], NV),
    // 2
    g(
        &[r"/(windows (?:phone|mobile|iot))(?: os)?[\/ ]?([\d\.]*)/i"],
        &[cap(NAME), map(VERSION, Func::StrMap(&WINDOWS_VERSION_MAP))],
    ),
    // 3
    g(
        &[r"/windows nt (6\.[23]); arm/i"],
        &[call(VERSION, Func::WinVer), fixed(NAME, "Windows RT")],
    ),
    // 4
    g(
        &[r"/(windows)[\/ ](3\.1|95|98|me|xp|vista|2000|7|8\.1|8|10|11|server 20\d\d)/i"],
        NV,
    ),
    // 5
    g(
        &[
            r"/windows nt ?(?:\)(?=[\d\.]))?([\d\.]+|\))?(?!.+xbox)/i",
            r"/\bwin(?=3|9|n)(?:nt)?([\d\.]+|;)?/i",
            r"/\bwin 9x (?:;(?=[\d\.]))?([\d\.]+|;)/i",
            r"/\bwin 9()/i",
        ],
        &[call(VERSION, Func::WinVer), fixed(NAME, "Windows")],
    ),
    // 6
    g(&[r"/(windows ce)\/?([\d\.]*)/i"], NV),
    // 7: new (case-sensitive `Version`), L839, new, new, new, L841
    g(
        &[
            r"/[adehimnop]{4,7}\b.*os 1[89]_\w* like.*\) (?:applewebkit\/[\w\.]+ \(khtml, like gecko\) )?(?-i:Version)\/((?:2[6-9]|[3-9]\d|[1-9]\d{2,})[\d\.]*)/i",
            r"/[adehimnop]{4,7}\b(?:.*os ([\w]+) like mac|; opera)/i",
            r"/(?:ios;fbsv\/|ip(?:hone|ad).+ios[\/ ]|ios[\/ ](?=.*ip(?:hone|ad)))([\w\.]+)/i",
            r"/ip(?:hone|ad) os ([\w\.]+)/i",
            r"/\btvos ?([\w\.]+)/i",
            r"/cfnetwork\/.+darwin/i",
        ],
        &[replace(VERSION, "/_/g", "."), fixed(NAME, "iOS")],
    ),
    // 8: L843, new
    g(
        &[
            r"/(mac os x) ?([\w\. ]*)/i",
            r"/(macintosh|mac_powerpc\b)(?!.+(?:haiku|morphos))/i",
        ],
        &[fixed(NAME, "macOS"), replace(VERSION, "/_/g", ".")],
    ),
    // 9
    g(&[r"/(harmonyos)[\/ ]?([\d\.]*)/i"], NV),
    // 10
    g(
        &[r"/droid ([\w\.]+)\b.+(android[- ]x86)/i"],
        &[cap(VERSION), cap(NAME)],
    ),
    // 11
    g(
        &[r"/android ([\d\.]+).*crkey/i"],
        &[cap(VERSION), fixed(NAME, "Chromecast Android")],
    ),
    // 12
    g(
        &[r"/fuchsia.*crkey\/([\d\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Chromecast Fuchsia")],
    ),
    // 13
    g(
        &[r"/crkey\/([\d\.]+).*devicetype\/smartspeaker/i"],
        &[cap(VERSION), fixed(NAME, "Chromecast SmartSpeaker")],
    ),
    // 14
    g(
        &[r"/linux.*crkey\/([\d\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Chromecast Linux")],
    ),
    // 15: L868
    g(
        &[r"/crkey\/([\d\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Chromecast")],
    ),
    // 16: L850
    g(
        &[r"/(ubuntu) ([\w\.]+) like android/i"],
        &[replace(NAME, "/(.+)/", "$1 Touch"), cap(VERSION)],
    ),
    // 17
    g(
        &[
            r"/(android|bada|blackberry|kaios|maemo|meego|openharmony|qnx|rim tablet os|sailfish|series40|symbian|tizen)\w*[-\/\.; ]?([\d\.]*)/i",
        ],
        NV,
    ),
    // 18
    g(
        &[r"/webos[\/ ]?(\d[\d\.]*)/i"],
        &[cap(VERSION), fixed(NAME, "webOS")],
    ),
    // 19
    g(
        &[
            r"/web0s;.+chrome\/(\d+)/i",
            r"/web0s;.+safari\/(\d+(?:\.\d+)?)/i",
        ],
        &[call(VERSION, Func::WebosVer), fixed(NAME, "webOS")],
    ),
    // 20: L855
    g(
        &[r"/\(bb(10);/i"],
        &[cap(VERSION), fixed(NAME, "BlackBerry")],
    ),
    // 21: L857
    g(
        &[r"/(?:symbian ?os|symbos|s60(?=;)|series ?60)[-\/ ]?([\w\.]*)/i"],
        &[cap(VERSION), fixed(NAME, "Symbian")],
    ),
    // 22
    g(
        &[r"/mozilla\/[\d\.]+ \((?:mobile|tablet|tv)(?:; [^;\)]+)?; rv:([\w\.]+).+ gecko\//i"],
        &[cap(VERSION), fixed(NAME, "Firefox OS")],
    ),
    // 23: L862
    g(
        &[r"/\b(?:hp)?wos(?:browser)?\/([\w\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "webOS")],
    ),
    // 24
    g(
        &[r"/watch(?: ?os[,\/ ]|\d,\d\/)([\d\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "watchOS")],
    ),
    // 25: L870
    g(
        &[r"/(cros) [\w]+(?:\)| ([\w\.]+)\b)/i"],
        &[fixed(NAME, "Chrome OS"), cap(VERSION)],
    ),
    // 26
    g(
        &[r"/kepler ([\w\.]+); aft/i"],
        &[cap(VERSION), fixed(NAME, "Vega OS")],
    ),
    // 27
    g(&[r"/steam ?deck/i"], &[fixed(NAME, "SteamOS")]),
    // 28
    g(&[r"/(pico)[^;\)]* os([\d\.]+)/i"], NV),
    // 29: L875, L876, new, L880, L883, new, new, new, L895, new, L889, L890, new
    g(
        &[
            r"/(netrange)mmh/i",
            r"/(nettv)\/(\d+\.[\w\.]+)/i",
            r"/(nintendo|playstation) (\w+)/i",
            r"/(xbox); +xbox ([^\);]+)/i",
            r"/\b(joli|palm)\b ?(?:os)?\/?([\w\.]*)/i",
            r"/linux.+(mint)[\/ ]?([\w\.]*)/i",
            r"/(mageia|vectorlinux|fuchsia|arcaos|arch(?= ?linux))[;l ]([\d\.]*)/i",
            r"/([kxln]?ubuntu|debian|suse|opensuse|gentoo|slackware|fedora|mandriva|centos|pclinuxos|red ?hat|zenwalk|linpus|raspbian|plan 9|minix|risc os|contiki|deepin|manjaro|elementary os|sabayon|linspire|knoppix)(?: gnu[\/ ]linux)?(?: enterprise)?(?:[- ]linux)?(?:-gnu)?[-\/ ]?(?!chrom|package)([-\w\.]*)/i",
            r"/((?:open)?solaris)[-\/ ]?([\w\.]*)/i",
            r"/(hurd|linux|morphos)(?: arm\w*| x86\w*| ppc\w*| ?)([\w\.]*)/i",
            r"/(gnu) ?([\w\.]*)/i",
            r"/\b([-frentopcghs]{0,5}bsd|dragonfly)[\/ ]?(?!amd|[ix346]{1,2}86)([\w\.]*)/i",
            r"/(haiku)(?: (r\d))?/i",
        ],
        NV,
    ),
    // 30
    g(
        &[r"/(sunos) ?([\d\.]*)/i"],
        &[fixed(NAME, "Solaris"), cap(VERSION)],
    ),
    // 31: new, new, L898
    g(
        &[
            r"/\b(aix)[ ;]([1-9\.]{0,4})/i",
            r"/\b(beos|os\/2|amigaos|morphos|openvms|hp-ux|serenityos)/i",
            r"/(unix) ?([\w\.]*)/i",
        ],
        NV,
    ),
];
