//! The functions named in the rule tables (1.0.42 helpers and the spec's `winVer`, `webosVer`,
//! `hbbtvVendor`). Each keeps a byte range when its result is a slice of the input.

use super::dsl::{Func, StrMap};
use crate::value::Value;

/// A piece of text a function works on, with its byte offset in the UA when it is a slice.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Text<'a> {
    pub(crate) s: &'a str,
    pub(crate) at: Option<usize>,
}

impl Text<'_> {
    pub(crate) fn sub(&self, a: usize, b: usize) -> Value {
        match self.at {
            Some(o) => Value::Range {
                start: o + a,
                end: o + b,
            },
            None => Value::Owned(self.s[a..b].to_owned()),
        }
    }

    pub(crate) fn whole(&self) -> Value {
        self.sub(0, self.s.len())
    }
}

/// JavaScript's `\s` set.
pub(crate) fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{B}' | '\u{C}' | '\r' | ' ' | '\u{A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    )
}

pub(crate) fn apply(func: Func, input: Option<Text<'_>>) -> Option<Value> {
    match func {
        Func::StrMap(m) => input.map(|t| str_map(m, t)),
        Func::Lower => input.map(lower),
        Func::Trim => input.map(trim),
        Func::WinVer => input.and_then(win_ver),
        Func::WebosVer => input.map(|t| Value::Static(webos_ver(t.s))),
        Func::HbbtvVendor => input.map(hbbtv_vendor),
        Func::WhatsAppOs => Some(Value::Static(if input.is_some_and(|t| t.s == "A") {
            "Android"
        } else {
            "iOS"
        })),
    }
}

/// 1.0.42 `strMapper`: the first key one of whose values occurs (case-insensitively) in the
/// input; `?` means undefined; otherwise the `'*'` fallback, otherwise the input unchanged.
fn str_map(map: &StrMap, t: Text<'_>) -> Value {
    let hay = t.s.to_lowercase();
    for (key, values) in map.entries {
        if values.iter().any(|v| hay.contains(&v.to_lowercase())) {
            return Value::Static(key);
        }
    }
    map.fallback.map_or_else(|| t.whole(), Value::Static)
}

fn lower(t: Text<'_>) -> Value {
    let low = t.s.to_lowercase();
    if low == t.s {
        t.whole()
    } else {
        Value::Owned(low)
    }
}

fn trim_start_offset(s: &str) -> usize {
    s.len() - s.trim_start_matches(is_js_space).len()
}

fn trim(t: Text<'_>) -> Value {
    t.sub(trim_start_offset(t.s), t.s.len())
}

fn hbbtv_vendor(t: Text<'_>) -> Value {
    let from = trim_start_offset(t.s);
    let rest = &t.s[from..];
    let bytes = rest.as_bytes();
    let cut = (0..bytes.len())
        .rev()
        .find(|&i| {
            bytes[i] == b'/'
                && bytes
                    .get(i + 1)
                    .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
        })
        .map_or(0, |i| i + 1);
    t.sub(from + cut, t.s.len())
}

fn win_ver(t: Text<'_>) -> Option<Value> {
    if t.s == ")" || t.s == ";" {
        return Some(Value::Static("NT"));
    }
    let mut from = 0;
    if t.s.len() >= 2 && t.s[..2].eq_ignore_ascii_case("nt") {
        from = 2;
        if t.s[from..].starts_with(' ') {
            from += 1;
        }
    }
    let rest = &t.s[from..];
    if rest.is_empty() {
        return None;
    }
    let mapped = match rest {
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
        _ => return Some(t.sub(from, t.s.len())),
    };
    Some(Value::Static(mapped))
}

fn webos_ver(s: &str) -> &'static str {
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
