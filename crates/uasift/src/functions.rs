//! The small functions the rule tables name.

use crate::props::{Func, StrMap};
use alloc::borrow::Cow;
use alloc::string::String;

/// JavaScript's `\s` set.
pub(crate) fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\t'..='\r' | ' ' | '\u{A0}' | '\u{1680}' | '\u{2000}'..='\u{200A}' | '\u{2028}'
            | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}' | '\u{FEFF}'
    )
}

pub(crate) fn apply(func: Func, input: Option<&str>) -> Option<Cow<'_, str>> {
    match func {
        Func::StrMap(map) => input.map(|s| lookup(map, s)),
        Func::Lower => input.map(lower),
        Func::Trim => input.map(|s| s.trim_start_matches(is_js_space).into()),
        Func::WinVer => input.and_then(windows_version),
        Func::WebosVer => input.map(|s| webos_version(s).into()),
        Func::HbbtvVendor => input.map(|s| hbbtv_vendor(s).into()),
        Func::WhatsAppOs => Some(if input == Some("A") { "Android" } else { "iOS" }.into()),
    }
}

fn lookup<'a>(map: &StrMap, s: &'a str) -> Cow<'a, str> {
    let found = map.entries.iter().find(|(_, needles)| {
        needles.iter().any(|needle| {
            s.as_bytes()
                .windows(needle.len())
                .any(|w| w.eq_ignore_ascii_case(needle.as_bytes()))
        })
    });
    match (found, map.fallback) {
        (Some(&(name, _)), _) | (None, Some(name)) => Cow::Borrowed(name),
        (None, None) => Cow::Borrowed(s),
    }
}

/// JavaScript's `toLowerCase`.
fn lower(s: &str) -> Cow<'_, str> {
    if s.is_ascii() && !s.bytes().any(|b| b.is_ascii_uppercase()) {
        return Cow::Borrowed(s);
    }
    Cow::Owned(s.to_lowercase())
}

/// The part of an HbbTV vendor field after its last `/` that a word character follows.
fn hbbtv_vendor(s: &str) -> &str {
    let rest = s.trim_start_matches(is_js_space);
    let cut = rest
        .as_bytes()
        .windows(2)
        .rposition(|w| w[0] == b'/' && (w[1].is_ascii_alphanumeric() || w[1] == b'_'))
        .map_or(0, |i| i + 1);
    &rest[cut..]
}

/// The release name of a Windows NT version; any other text is kept, without a leading `NT`.
fn windows_version(s: &str) -> Option<Cow<'_, str>> {
    if s == ")" || s == ";" {
        return Some("NT".into());
    }
    let rest = match s.get(..2) {
        Some(nt) if nt.eq_ignore_ascii_case("nt") => s[2..].strip_prefix(' ').unwrap_or(&s[2..]),
        _ => s,
    };
    let name = match rest {
        "" => return None,
        "5.0" | "5.01" => "2000",
        "5.1" | "5.2" => "XP",
        "6.0" => "Vista",
        "6.1" => "7",
        "6.2" => "8",
        "6.3" => "8.1",
        "6.4" | "10" | "10.0" => "10",
        "4.0" => "NT 4.0",
        "3.51" => "NT 3.51",
        "4.90" => "ME",
        other => other,
    };
    Some(name.into())
}

/// The webOS release that shipped a browser engine version.
fn webos_version(s: &str) -> &'static str {
    match s {
        "537.41" => "1",
        "538.2" => "2",
        "38" => "3",
        "53" => "4",
        "68" => "5",
        "79" => "6",
        "87" => "22",
        "94" => "23",
        "108" => "24",
        "120" => "25",
        _ => "TV",
    }
}

/// The digits of `version` before its first `.`, other characters dropped.
pub(crate) fn major<'a>(version: &Cow<'a, str>) -> Cow<'a, str> {
    let plain = |s: &str| {
        let end = s.find('.').unwrap_or(s.len());
        s[..end].bytes().all(|b| b.is_ascii_digit()).then_some(end)
    };
    if let Some(end) = plain(version) {
        return match version {
            Cow::Borrowed(s) => Cow::Borrowed(&s[..end]),
            Cow::Owned(s) => Cow::Owned(s[..end].into()),
        };
    }
    let digits = version.split('.').next().unwrap_or_default();
    Cow::Owned(
        digits
            .chars()
            .filter(char::is_ascii_digit)
            .collect::<String>(),
    )
}
