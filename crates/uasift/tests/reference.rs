//! Compares the shipped matcher with an independent engine: the same rules run by the `regex`
//! and `fancy-regex` crates (`uasift-rules`). Also the promises for any input: no panic, and time
//! that does not explode.

use proptest::prelude::*;
use std::time::{Duration, Instant};
use uasift::{Extension, Parser, UserAgent};
use uasift_rules::{normalize_ua, parse, ExtId, Key};

const EXTENSIONS: [(Extension, ExtId); 10] = [
    (Extension::Bots, ExtId::Bots),
    (Extension::Clis, ExtId::Clis),
    (Extension::Crawlers, ExtId::Crawlers),
    (Extension::ExtraDevices, ExtId::ExtraDevices),
    (Extension::Emails, ExtId::Emails),
    (Extension::Fetchers, ExtId::Fetchers),
    (Extension::InApps, ExtId::InApps),
    (Extension::Libraries, ExtId::Libraries),
    (Extension::MediaPlayers, ExtId::MediaPlayers),
    (Extension::Vehicles, ExtId::Vehicles),
];

fn same(raw: &str, pairs: &[(Extension, ExtId)]) {
    let (ours, theirs): (Vec<_>, Vec<_>) = pairs.iter().copied().unzip();
    let got: UserAgent = Parser::new(&ours).parse(raw);
    let ua = normalize_ua(raw);
    let want = parse(ua, &theirs);
    let fields = [
        (
            "browser.name",
            &got.browser.name,
            want.browser.text(Key::Name, ua),
        ),
        (
            "browser.version",
            &got.browser.version,
            want.browser.text(Key::Version, ua),
        ),
        (
            "browser.major",
            &got.browser.major,
            want.browser.text(Key::Major, ua),
        ),
        (
            "browser.type",
            &got.browser.kind,
            want.browser.text(Key::Type, ua),
        ),
        (
            "cpu",
            &got.cpu.architecture,
            want.cpu.text(Key::Architecture, ua),
        ),
        (
            "device.type",
            &got.device.kind,
            want.device.text(Key::Type, ua),
        ),
        (
            "device.vendor",
            &got.device.vendor,
            want.device.text(Key::Vendor, ua),
        ),
        (
            "device.model",
            &got.device.model,
            want.device.text(Key::Model, ua),
        ),
        (
            "engine.name",
            &got.engine.name,
            want.engine.text(Key::Name, ua),
        ),
        (
            "engine.version",
            &got.engine.version,
            want.engine.text(Key::Version, ua),
        ),
        ("os.name", &got.os.name, want.os.text(Key::Name, ua)),
        (
            "os.version",
            &got.os.version,
            want.os.text(Key::Version, ua),
        ),
    ];
    for (name, got, want) in fields {
        assert_eq!(got.as_deref(), want, "{name} of {raw:?} with {ours:?}");
    }
}

/// Pieces that appear in the rules, so that random strings reach them.
const PIECES: &[&str] = &[
    "Mozilla/5.0 ",
    "(",
    ")",
    "; ",
    ";",
    "Android 13",
    "Linux; ",
    "Windows NT 10.0",
    "windows nt ",
    "Mac OS X 10_15_7",
    "iPhone",
    "iPad",
    "Macintosh",
    "Chrome/120.0.0.0",
    " Mobile ",
    "Safari/537.36",
    "AppleWebKit/537.36",
    "(KHTML, like Gecko)",
    "Gecko/20100101",
    "Firefox/121.0",
    " Build/",
    " bui",
    "SM-G991B",
    "sm-t",
    "lg-",
    "LG watch",
    "netcast",
    "curl/8.0",
    "GPTBot/1.1",
    "rv:",
    "_",
    ".",
    "/",
    " ",
    "opt/_",
    "Edg/120",
    "OPR/100",
    "whatsapp/2.1 A",
    "hbbtv/1.2.3 (",
    "; Samsung;x",
    "crkey/",
    "x86_64",
    "arm64",
    "armv7l",
    "droid 9; ",
    "ppc mac",
    "é",
    "\u{2028}",
    "\u{1F600}",
    "ſ",
    "K",
    "\u{A0}",
    "kobo",
    "ereader",
    "Version/17.0",
    "Version/26.1",
    "iphone os 18_6 like mac os x) ",
    "MSIE 10.0",
    "Trident/7.0",
    "ubuntu",
    "comodo_dragon/1",
    "hm1 build/hm1",
    "web0s;",
    "nokia",
    "moto 360",
    "1",
    "9",
    "quest 3",
    "vr",
    "tablet",
    "tv",
    "lenovo ",
    "yandexbot/3.0; mirrordetector",
    "fban/fbios",
    "\n",
];

fn user_agent() -> impl Strategy<Value = String> {
    let piece = prop_oneof![
        8 => prop::sample::select(PIECES).prop_map(str::to_string),
        1 => any::<char>().prop_map(String::from),
        1 => "[a-zA-Z0-9._ ;/()-]{1,6}",
    ];
    prop::collection::vec(piece, 0..30).prop_map(|v| v.concat())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(20_000))]

    #[test]
    fn agrees_with_the_reference(raw in user_agent(), ext in 0usize..10) {
        same(&raw, &[]);
        same(&raw, &EXTENSIONS[ext..=ext]);
        same(&raw, &EXTENSIONS);
    }
}

/// Long repetitions of every piece and every pair of pieces: the inputs that make a backtracking
/// engine slow. The limit is far above what a parse takes, and far below an explosion.
#[test]
fn hostile_input_stays_fast() {
    let everything: Vec<Extension> = EXTENSIONS.iter().map(|(e, _)| *e).collect();
    let parser = Parser::new(&everything);
    let mut worst = (Duration::ZERO, String::new());
    for a in PIECES {
        for b in PIECES {
            let mut text = String::new();
            while text.len() < 500 {
                text += a;
                text += b;
            }
            let start = Instant::now();
            std::hint::black_box(parser.parse(&text));
            let took = start.elapsed();
            if took > worst.0 {
                worst = (took, text);
            }
        }
    }
    println!(
        "slowest: {:?} for {:?}",
        worst.0,
        &worst.1[..worst.1.len().min(60)]
    );
    assert!(worst.0 < Duration::from_millis(250), "{worst:?}");
}
