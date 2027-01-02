//! One number that depends on every field of a lot of results. The program in main.rs prints it as
//! the computer gets it, and check.mjs compares that with what WebAssembly gets.
use std::fmt::Write;

use uasift::{Extension, Parser};

/// One user agent per line; check.mjs writes the file and names it when it builds this crate.
static CORPUS: &str = include_str!(env!("UASIFT_CORPUS"));

const EXTENSIONS: [Extension; 6] = [
    Extension::Bots,
    Extension::Emails,
    Extension::ExtraDevices,
    Extension::InApps,
    Extension::MediaPlayers,
    Extension::Vehicles,
];

/// FNV-1a over the text of the results.
struct Digest(u64);

impl Write for Digest {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        for byte in text.bytes() {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01B3);
        }
        Ok(())
    }
}

/// Every user agent of the corpus, parsed without and with extensions.
pub fn digest() -> u64 {
    let mut digest = Digest(0xCBF2_9CE4_8422_2325);
    for line in CORPUS.lines() {
        let extended = Parser::new(&EXTENSIONS).parse(line);
        write!(digest, "{:?} {extended:?}", uasift::parse(line)).unwrap();
    }
    digest.0
}

/// [`digest`] for JavaScript.
#[no_mangle]
pub extern "C" fn uasift_digest() -> u64 {
    digest()
}
