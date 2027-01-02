//! The MediaPlayers extension (spec 02 §6). Its groups start from the MediaPlayers object of
//! ua-parser-js 2.0.0-alpha.3 `src/extensions/ua-parser-extensions.js` (MIT, Copyright Faisal
//! Salman), reordered and extended as the spec's table states.

use crate::reference::dsl::*;

pub(crate) static MEDIA_PLAYERS: &[Group] = &[
    // 1
    g(
        &[r"/(applecoremedia|appletv)\/([\w\.]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 2
    g(
        &[r"/(coremedia) v([\w\._]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 3
    g(
        &[r"/(ares|ossproxy|clementine|music player daemon|nexplayer) ([\w\.-]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 4
    g(
        &[r"/^(aqualung|lyssna|bsplayer)\/([\w\.-]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 5
    g(
        &[
            r"/^(audacious|audimusicstream|amarok|bass|core|gnomemplayer|music on console|nsplayer|psp-internetradioplayer|videos)\/([\w\.-]+)/i",
        ],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 6
    g(
        &[r"/^(nero (?:home|scout))\/([\w\.-]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 7
    g(
        &[r"/^(nokia\d+)\/([\w\.-]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 8
    g(
        &[
            r"/^(quicktime|rma|radioapp|radioclientapplication|soundtap|totem|stagefright|streamium)\/([\w\.-]+)/i",
        ],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 9
    g(
        &[r"/^(xbmc|gvfs|xine|xmms|irapp)\/([\w\.-]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 10
    g(
        &[r"/(lg player) ([\d\.]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 11
    g(
        &[r"/player\/(lg player) ([\w\.-]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 12
    g(
        &[r"/(gstreamer) souphttpsrc.+libsoup\/([\w\.-]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 13
    g(
        &[r"/(htc streaming player) [\w_]+ \/ ([\d\.]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 14
    g(
        &[r"/(lavf)([\d\.]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 15
    g(
        &[r"/(mplayer)(?: |\/)(?:(?:sherpya-){0,1}svn)(?:-| )(r\d+(?:-\d+[\w\.-]+))/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 16
    g(
        &[r"/ (songbird)\/([\w\.-]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 17
    g(
        &[r"/(winamp)3 version ([\w\.-]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 18
    g(
        &[r"/(vlc) media player - version ([\w\.]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 19
    g(
        &[r"/(vlc)\/([\w\.-]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 20
    g(
        &[r"/^(smp)\/([\d\.]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 21
    g(
        &[r"/^(foobar2000)\/([\d\.]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 22
    g(
        &[r"/^(itunes)\/([\d\.]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 23
    g(
        &[r"/com\.(riseupradioalarm)\/([\d\.]*)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 24
    g(
        &[r"/(mplayer)(?: |\/)([\w\.-]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 25
    g(
        &[r"/(mplayer) unknown-([\w\.\-]+)/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 26
    g(
        &[r"/(flrp)\/([\w\.-]+)/i"],
        &[
            fixed(NAME, "Flip Player"),
            cap(VERSION),
            fixed(TYPE, "mediaplayer"),
        ],
    ),
    // 27
    g(
        &[
            r"/(fstream|nativehost|queryseekspider|yourmuze|media player classic|nero showtime|ocms-bot|tapinradio|tunein radio|winamp|inlight radio|mplayer)/i",
        ],
        &[cap(NAME), fixed(TYPE, "mediaplayer")],
    ),
    // 28
    g(
        &[r"/(windows)\/([\w\.-]+) upnp\/[\d\.]+ dlnadoc\/[\d\.]+ home media server/i"],
        &[cap(NAME), cap(VERSION), fixed(TYPE, "mediaplayer")],
    ),
    // 29
    g(
        &[r"/(htc_one_s|windows-media-player)\/([\w\.-]+)/i"],
        &[
            replace(NAME, r"/[_-]/g", " "),
            cap(VERSION),
            fixed(TYPE, "mediaplayer"),
        ],
    ),
    // 30
    g(
        &[r"/(wmplayer)\/([\w\.-]+)/i"],
        &[
            replace(NAME, r"/-/g", " "),
            cap(VERSION),
            fixed(TYPE, "mediaplayer"),
        ],
    ),
    // 31
    g(
        &[r"/(rad.io) ([\d\.]+)/i"],
        &[
            fixed(NAME, "rad.io"),
            cap(VERSION),
            fixed(TYPE, "mediaplayer"),
        ],
    ),
    // 32
    g(
        &[r"/(radio.(?:de|at|fr)) ([\d\.]+)/i"],
        &[
            fixed(NAME, "rad.io"),
            cap(VERSION),
            fixed(TYPE, "mediaplayer"),
        ],
    ),
];
