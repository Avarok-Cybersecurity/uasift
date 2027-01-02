//! The Crawlers extension (spec 02 §6), in table order.

use crate::reference::dsl::*;

pub(crate) static CRAWLERS: &[Group] = &[
    // 1
    g(
        &[
            r"/((?:duckduckgo\-favicons\-bot|onespot\-scraperbot|sbintuitionsbot|kimi\-searchbot|awariosmartbot|amzn\-searchbot|perplexitybot|oai\-searchbot|awariorssbot|qualifiedbot|kangaroo bot|duckduckbot|linkedinbot|surdotlybot|facebookbot|borderxbot|awariobot|amazonbot|ahrefsbot|mojeekbot|criteobot|seznambot|contxbot|coveobot|swiftbot|bravebot|adidxbot|kagibot|bingbot|mj12bot|kimibot|iaskbot|yepbot|exabot|dotbot|gptbot|ccbot)|semrushbot)\/([\w\.-]+)/i",
            r"/(algolia crawler(?: renderscript)?)\/?([\w\.]*)/i",
            r"/(applebot(?:-extended)?)\/?([\w\.]*)/i",
            r"/(baiduspider[-acdefgimnoprsvw]{0,7})\/?([\w\.]*)/i",
            r"/(anthropic-ai|claude(?:bot|-searchbot|-web))\/?([\w\.]*)/i",
            r"/(coccocbot-(?:web|image))\/([\w\.]+)/i",
            r"/(daum(?:oa(?:-image)?)?|hubspot crawler)[\/ ]([\w\.]+)/i",
            r"/(facebookexternalhit|meta\-externalagent|meta\-externalads|meta\-webindexer|facebookcatalog)\/([\w\.]+)/i",
            r"/(googlebot(?:-image|-news|-video)?|google-inspectiontool|googleother(?:-image|-video)?|storebot-google)\/?([\w\.]*)/i",
            r"/(archive\.org_bot|ia_archiver)\/?([\w\.]*)/i",
            r"/(qwantbot(?:-news)?)[-\w]*\/?([\w\.]*)/i",
            r"/(semrushbot[-abcfimostw]*)\/?([\w\.-]*)/i",
            r"/(sogou orion spider|sogou news spider|sogou head spider|sogou web spider|sogou pic spider)\/([\w\.]+)/i",
            r"/(y\!j\-asr|y\!j\-brw)\/([\w\.]+)/i",
            r"/(yandex(?:mobilescreenshotbot|renderresourcesbot|accessibilitybot|additionalbot|screenshotbot|mobilebot|spravbot|combot|bot)(?!.*mirrordetector)|yandex(?:imageresizer|videoparser|webmaster|verticals|ontodbapi|favicons|metrika|partner|tracker|ontodb|market|images|vertis|blogs|media|video|turbo|adnet|news|rca))\/([\w\.]+)/i",
            r"/(yeti)\/([\w\.]+)/i",
            r"/(cloudflarebrowserrenderingcrawler|startpageprivateimageproxy|screaming frog seo spider|velenpublicwebcrawler|cloudflare\-autorag|brightedge crawler|webzio\-extended|huggingface\-bot|audisto crawler|chatglm\-spider|magpie\-crawler|firecrawlagent|replicate\-bot|together\-bot|yisouspider|runpod\-bot|linespider|omgilibot|twinagent|freespoke|cotoyogi|linerbot|aihitbot|pangubot|timpibot|fishbot|blexbot|diffbot|xai\-bot|omgili|msnbot|zumbot|youbot)\/?([\w\.]*)/i",
        ],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "crawler")],
    ),
    // 2
    g(
        &[r"/ev-crawler\/([\w\.]+)/i"],
        &[
            cap(VERSION),
            fixed(NAME, "Headline"),
            fixed(TYPE, "crawler"),
        ],
    ),
    // 3
    g(
        &[r"/(yandexbot\/([\w\.]+); mirrordetector)/i"],
        &[
            replace(NAME, r"/\/[\w\.]+;/", ""),
            cap(VERSION),
            fixed(TYPE, "crawler"),
        ],
    ),
    // 4
    g(
        &[
            r"/(google\-cloudvertexbot|mediapartners\-google|adsbot\-google\-mobile|google\-notebooklm|google\-extended|google\-safety|adsbot\-google|apis\-google)/i",
            r"/\b(cohere\-training\-data\-crawler|dataforseobot|atlassian\-bot|imagesiftbot|tiktokspider|yahoo\! slurp|seekportbot|deepseekbot|aspiegelbot|turnitinbot|marginalia|bytespider|baidu\-ads|360spider-?|petalbot|proximic|yacybot|ai2bot|webzio|botify|teoma|v0bot|siteimprove(?=bot|\.com))/i",
        ],
        &[cap(NAME), fixed(TYPE, "crawler")],
    ),
];
