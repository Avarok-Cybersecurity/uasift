#![no_main]

use libfuzzer_sys::fuzz_target;
use uasift::{is_ai_assistant, is_ai_crawler, is_bot, Extension, Parser};

const EXTENSIONS: [Extension; 6] = [
    Extension::Bots,
    Extension::Emails,
    Extension::ExtraDevices,
    Extension::InApps,
    Extension::MediaPlayers,
    Extension::Vehicles,
];

fuzz_target!(|data: &[u8]| {
    let Ok(ua) = std::str::from_utf8(data) else {
        return;
    };
    let plain = uasift::parse(ua);
    for (one, all) in [
        (&plain.browser.version, &Parser::new(&[]).browser(ua).version),
        (&plain.os.version, &Parser::new(&[]).os(ua).version),
        (&plain.device.model, &Parser::new(&[]).device(ua).model),
    ] {
        assert_eq!(one, all);
    }
    let _ = Parser::new(&EXTENSIONS).parse(ua);
    let _ = (is_bot(ua), is_ai_crawler(ua), is_ai_assistant(ua));
});
