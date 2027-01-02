//! The CLIs, Emails, Fetchers, InApps, Libraries and Vehicles extensions (spec 02 §6). CLIs and
//! Emails start from the objects of the same names in ua-parser-js 2.0.0-alpha.3
//! `src/extensions/ua-parser-extensions.js` (MIT, Copyright Faisal Salman).

use crate::reference::dsl::*;

pub(crate) static CLIS: &[Group] = &[
    // 1
    g(
        &[r"/(curl|elinks|httpie|lynx|powershell|wget)[\/ ]\(?([\w\.-]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "cli")],
    ),
];

pub(crate) static EMAILS: &[Group] = &[
    // 1
    g(
        &[
            r"/(airmail|alpine|aquamail|balsa|barca|bluemail|canary|claws mail|daummail|emclient|eudora|evolution|fairemail|foxmail|geary|gnus|horde::imp|incredimail|k-9 mail|kmail2?|kontact|lotus-notes|mailbird|mailmate|mailspring|macoutlook|mutt|navermailapp|newton|nine|nylasmail|pegasus mail|pocomail|polymail|postbox|proton ?mail bridge|proton ?mail|r2mail2|rainloop|roundcube webmail|samsungemail|sparkdesktop|sparrow|spicebird|squirrelmail|sylpheed|the bat!|thunderbird|trojita|turnpike|tutanota-desktop|wanderlust|windows-live-mail|zohomail-desktop|(?:microsoft )?outlook(?:-express)?|yahoo ?(?:mail|mobile))(?:(?:mail|messenger).*?mail; |[\/ ])([\w\.-]+)/i",
        ],
        &[
            replace(NAME, r"/^Yahoo ?(?:Mail|Mobile)$/", "Yahoo Mail"),
            cap(VERSION),
            fixed(TYPE, "email"),
        ],
    ),
    // 2
    g(
        &[
            r"/(mail)\/([\w\.]+) cfnetwork/i",
            r"/(zimbra)\/([\w\.-]+)/i",
        ],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "email")],
    ),
];

pub(crate) static FETCHERS: &[Group] = &[
    // 1
    g(
        &[
            r"/(ahrefssiteaudit|amzn-user|asana|bingpreview|bitlybot|blueno|bufferlinkpreviewbot|chatgpt-user|claude-user|cohere-ai|discordbot|duckassistbot|flipboardproxy|google-site-verification|hubspot page fetcher|iframely|kakaotalk-scrap|kimi-user|linkedinbot|mastodon|meta-externalfetcher|microsoftpreview|mistralai-user|perplexity-user|pinterestbot|redditbot|rogerbot|siteauditbot|twitterbot|uptimebot|uptimerobot|wardbot|whatsapp|yadirectfetcher|yandexcalendar|yandexdirectdyn|yandexdirect|yandexfordomain|yandexpagechecker|yandexsearchshop|zoombot)\/([\w\.]+)/i",
            r"/(bluesky) cardyb\/([\w\.]+)/i",
            r"/(feedly)(?:bot)?\/([\w\.]+)/i",
            r"/agent-(novaact)\/([\w\.]+)/i",
            r"/(skypeuripreview) preview\/([\w\.]+)/i",
            r"/(slack(?:bot)?(?:-imgproxy|-linkexpanding)?) ([\w\.]+)/i",
        ],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "fetcher")],
    ),
    // 2
    g(
        &[
            r"/(better uptime bot|feedfetcher-google|gemini-deep-research|googledocs|googleimageproxy|google-pagerenderer|google-read-aloud|googleproducer|keybasebot|snap url preview|telegrambot|vercel-favicon-bot|vercel-screenshot-bot|vercelbot|vercelflags|verceltracing|yandexsitelinks|yandexuserproxy|virustotal(?=cloud))/i",
            r"/(lighthouse)$/i",
        ],
        &[cap(NAME), fixed(TYPE, "fetcher")],
    ),
];

pub(crate) static FETCHERS_OS: &[Group] = &[
    // 1
    g(
        &[r"/whatsapp\/[\d\.]+ ([ai])/i"],
        &[call(NAME, Func::WhatsAppOs)],
    ),
];

pub(crate) static IN_APPS: &[Group] = &[
    // 1
    g(
        &[
            r"/\b(discord|figma|mattermost|notion|postman|rambox|rocket\.chat|slack|teams)\/([\w\.]+).+?(?:electron\/|; ios)/i",
            r"/(flipboard)\/([\w\.]+)/i",
        ],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "inapp")],
    ),
    // 2
    g(
        &[
            r"/(evernote) windows/i",
            r"/(teams)mobile-(?:ios|android)/i",
        ],
        &[cap(NAME), fixed(TYPE, "inapp")],
    ),
    // 3
    g(
        &[r"/chatlyio\/([\d\.]+)/i"],
        &[cap(VERSION), fixed(NAME, "Slack"), fixed(TYPE, "inapp")],
    ),
    // 4
    g(
        &[r"/appname\/ultralite app_version\/([\w\.]+)/i"],
        &[
            cap(VERSION),
            fixed(NAME, "TikTok Lite"),
            fixed(TYPE, "inapp"),
        ],
    ),
    // 5
    g(
        &[r"/\) code\/([\w\.]+).+electron\//i"],
        &[cap(VERSION), fixed(NAME, "VS Code"), fixed(TYPE, "inapp")],
    ),
    // 6
    g(
        &[r"/jp\.co\.yahoo\.(?:android\.yjtop|ipn\.appli)\/([\d\.]+)/i"],
        &[
            cap(VERSION),
            fixed(NAME, "Yahoo! Japan"),
            fixed(TYPE, "inapp"),
        ],
    ),
    // 7
    g(
        &[r"/^(chatgpt)[\/ ]([\w\.-]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "inapp")],
    ),
];

pub(crate) static LIBRARIES: &[Group] = &[
    // 1
    g(
        &[
            r"/^(apache-httpclient|axios|bun|dart|deno|go-http-client|got|guzzlehttp|hackney|http\.rb|java(?:-http-client)?|jetty|libwww-perl|lua-resty-http|needle|node-fetch|node\.js|node-superagent|okhttp|ocaml-cohttp|php-soap|postmanruntime|python-(?:httpx|urllib[23]?|requests)|rest-client|scrapy)\/([\w\.]+)/i",
            r"/(adobeair|aiohttp|jsdom)\/([\w\.]+)/i",
            r"/(nutch)-([\w\.-]+)$/i",
        ],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "library")],
    ),
    // 2
    g(
        &[r"/(node-fetch|phpcrawl|undici)/i"],
        &[cap(NAME), fixed(TYPE, "library")],
    ),
];

pub(crate) static VEHICLES: &[Group] = &[
    // 1
    g(&[r"/aftlbt962e2/i"], &[fixed(VENDOR, "BMW")]),
    // 2
    g(&[r"/dilink.+(byd) auto/i"], &[cap(VENDOR)]),
    // 3
    g(
        &[r"/aftlft962x3/i"],
        &[fixed(VENDOR, "Jeep"), fixed(MODEL, "Wagooner")],
    ),
    // 4
    g(&[r"/(rivian) (r1t)/i"], &[cap(VENDOR), cap(MODEL)]),
];
