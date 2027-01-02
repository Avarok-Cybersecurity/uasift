//! The result types.

use crate::functions::major;
use crate::props::{Key, Values};
use alloc::borrow::Cow;

/// A value: borrowed from the input or from the rule tables unless a rule had to rewrite it.
pub type Text<'a> = Option<Cow<'a, str>>;

/// Everything read from one user-agent string.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserAgent<'a> {
    /// The program that sent it.
    pub browser: Browser<'a>,
    /// The processor.
    pub cpu: Cpu<'a>,
    /// The device.
    pub device: Device<'a>,
    /// The rendering engine.
    pub engine: Engine<'a>,
    /// The operating system.
    pub os: Os<'a>,
}

/// The program that sent the string: a browser, or with an [`Extension`](crate::Extension) a
/// crawler, library, mail client and so on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Browser<'a> {
    /// The name.
    pub name: Text<'a>,
    /// The version as the string gives it, or a release name (`XP`).
    pub version: Text<'a>,
    /// The digits of `version` before the first dot; present whenever `version` is.
    pub major: Text<'a>,
    /// `inapp` from the built-in rules; `crawler`, `cli`, `email`, `fetcher`, `library` or
    /// `mediaplayer` from the extensions. Absent for an ordinary browser.
    pub kind: Text<'a>,
}

/// The processor, where the string names one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cpu<'a> {
    /// `amd64`, `arm64`, `ia32`, ...
    pub architecture: Text<'a>,
}

/// The device.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Device<'a> {
    /// `mobile`, `tablet`, `smarttv`, `console`, `wearable`, `xr` or `embedded`. Absent for a
    /// desktop computer, which a user-agent string does not say outright.
    pub kind: Text<'a>,
    /// The maker: `Apple`, `Samsung`, ...
    pub vendor: Text<'a>,
    /// The model as the string gives it: `iPhone`, `SM-G991B`, ...
    pub model: Text<'a>,
}

/// The rendering engine.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Engine<'a> {
    /// The name.
    pub name: Text<'a>,
    /// The version as the string gives it, or a release name (`XP`).
    pub version: Text<'a>,
}

/// The operating system.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Os<'a> {
    /// The name.
    pub name: Text<'a>,
    /// The version as the string gives it, or a release name (`XP`).
    pub version: Text<'a>,
}

fn take<'a>(values: &mut Values<'a>, key: Key) -> Text<'a> {
    values[key as usize].take()
}

impl<'a> From<Values<'a>> for Browser<'a> {
    fn from(mut v: Values<'a>) -> Self {
        let version = take(&mut v, Key::Version);
        Browser {
            name: take(&mut v, Key::Name),
            major: version.as_ref().map(major),
            version,
            kind: take(&mut v, Key::Type),
        }
    }
}

impl<'a> From<Values<'a>> for Cpu<'a> {
    fn from(mut v: Values<'a>) -> Self {
        Cpu {
            architecture: take(&mut v, Key::Architecture),
        }
    }
}

impl<'a> From<Values<'a>> for Device<'a> {
    fn from(mut v: Values<'a>) -> Self {
        Device {
            kind: take(&mut v, Key::Type),
            vendor: take(&mut v, Key::Vendor),
            model: take(&mut v, Key::Model),
        }
    }
}

impl<'a> From<Values<'a>> for Engine<'a> {
    fn from(mut v: Values<'a>) -> Self {
        Engine {
            name: take(&mut v, Key::Name),
            version: take(&mut v, Key::Version),
        }
    }
}

impl<'a> From<Values<'a>> for Os<'a> {
    fn from(mut v: Values<'a>) -> Self {
        Os {
            name: take(&mut v, Key::Name),
            version: take(&mut v, Key::Version),
        }
    }
}
