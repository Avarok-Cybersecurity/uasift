//! The data model of a rule table, mirroring the regex-map format of spec 02 §1 and §4.
//!
//! A table is an ordered list of [`Group`]s. A group's regexes are JS literals tried in order;
//! the first match anywhere in the ordered list decides and its group's [`Prop`]s are applied
//! to the captures: the i-th prop entry is paired with capture `$i`.

pub(crate) use crate::value::Key;

pub(crate) const NAME: Key = Key::Name;
pub(crate) const VERSION: Key = Key::Version;
pub(crate) const TYPE: Key = Key::Type;
pub(crate) const VENDOR: Key = Key::Vendor;
pub(crate) const MODEL: Key = Key::Model;
pub(crate) const ARCHITECTURE: Key = Key::Architecture;

#[derive(Debug)]
pub(crate) struct Group {
    pub(crate) res: &'static [&'static str],
    pub(crate) props: &'static [Prop],
}

/// One prop entry (spec 02 §4). Each consumes one capture position.
#[derive(Debug)]
pub(crate) enum Prop {
    /// `'key'`: `key = $i`, unset when `$i` is empty or missing.
    Cap(Key),
    /// `['key', value]`: a fixed value, whatever `$i` is.
    Fixed(Key, &'static str),
    /// `['key', fn]`: `key = fn($i)`; `fn` also sees an empty or missing capture.
    Call(Key, Func),
    /// `['key', fn, arg]`: `key = $i ? fn($i, arg) : undefined` (the argument lives in `Func`).
    Map(Key, Func),
    /// `['key', regex, replacement]`: `key = $i ? $i.replace(regex, replacement) : undefined`.
    Replace(Key, &'static str, &'static str),
    /// `['key', regex, replacement, fn]`: as `Replace`, then `fn` on the result.
    ReplaceThen(Key, &'static str, &'static str, Func),
}

/// The functions the built-in tables call.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Func {
    /// 1.0.42 `strMapper(str, map)`.
    StrMap(&'static StrMap),
    /// 1.0.42 `lowerize`.
    Lower,
    /// 1.0.42 `trim` without a length: remove leading JS whitespace.
    Trim,
    /// spec 05 `winVer`.
    WinVer,
    /// spec 05 `webosVer`.
    WebosVer,
    /// spec 06 `hbbtvVendor`.
    HbbtvVendor,
    /// spec 02 Fetchers `os`: `"Android"` when the capture is exactly `A`, else `"iOS"`.
    WhatsAppOs,
}

/// A 1.0.42 string map. `entries` must be listed in JavaScript property-enumeration order
/// (integer-like keys first, ascending), because `strMapper` returns the first key whose value
/// is a substring of the input. `fallback` is the `'*'` entry.
#[derive(Debug)]
pub(crate) struct StrMap {
    pub(crate) entries: &'static [(&'static str, &'static [&'static str])],
    pub(crate) fallback: Option<&'static str>,
}

pub(crate) const fn g(res: &'static [&'static str], props: &'static [Prop]) -> Group {
    Group { res, props }
}

pub(crate) const fn cap(key: Key) -> Prop {
    Prop::Cap(key)
}

pub(crate) const fn fixed(key: Key, value: &'static str) -> Prop {
    Prop::Fixed(key, value)
}

pub(crate) const fn call(key: Key, func: Func) -> Prop {
    Prop::Call(key, func)
}

pub(crate) const fn map(key: Key, func: Func) -> Prop {
    Prop::Map(key, func)
}

pub(crate) const fn replace(key: Key, re: &'static str, with: &'static str) -> Prop {
    Prop::Replace(key, re, with)
}

pub(crate) const fn replace_then(key: Key, re: &'static str, with: &'static str, f: Func) -> Prop {
    Prop::ReplaceThen(key, re, with, f)
}
