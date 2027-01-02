//! Applying a deciding group's prop entries to its captures (spec 02 §4), JavaScript
//! `String.prototype.replace` semantics, and the `major` post-step (spec 02 §4.1).

use super::compiled::Caps;
use super::dsl::{Func, Prop};
use super::funcs::{self, Text};
use crate::jsre;
use crate::value::{Key, Props, Value};

/// A prop entry with its replacement regex compiled.
pub(crate) enum CProp {
    Cap(Key),
    Fixed(Key, &'static str),
    Call(Key, Func),
    Map(Key, Func),
    Replace(Key, JsReplace, Option<Func>),
}

/// A compiled `replace(regex, replacement)` call.
pub(crate) struct JsReplace {
    re: regex::Regex,
    global: bool,
    with: &'static str,
}

impl CProp {
    pub(crate) fn build(p: &Prop) -> Result<CProp, String> {
        Ok(match *p {
            Prop::Cap(k) => CProp::Cap(k),
            Prop::Fixed(k, v) => CProp::Fixed(k, v),
            Prop::Call(k, f) => CProp::Call(k, f),
            Prop::Map(k, f) => CProp::Map(k, f),
            Prop::Replace(k, re, with) => CProp::Replace(k, JsReplace::build(re, with)?, None),
            Prop::ReplaceThen(k, re, with, f) => {
                CProp::Replace(k, JsReplace::build(re, with)?, Some(f))
            }
        })
    }

    fn key(&self) -> Key {
        match *self {
            CProp::Cap(k) | CProp::Fixed(k, _) | CProp::Call(k, _) | CProp::Map(k, _) => k,
            CProp::Replace(k, ..) => k,
        }
    }
}

impl JsReplace {
    pub(crate) fn build(lit: &str, with: &'static str) -> Result<JsReplace, String> {
        let global = jsre::split_literal(lit)?.global;
        Ok(JsReplace {
            re: jsre::compile_plain(lit)?,
            global,
            with,
        })
    }

    /// `text.replace(regex, with)`; the input is returned unchanged (as a range when it was
    /// one) when the regex does not match.
    pub(crate) fn apply(&self, t: Text<'_>) -> Value {
        let mut out = String::new();
        let mut last = 0;
        let mut matched = false;
        for c in self.re.captures_iter(t.s) {
            matched = true;
            let m = c.get(0).map_or((0, 0), |m| (m.start(), m.end()));
            out.push_str(&t.s[last..m.0]);
            substitute(&mut out, self.with, &c, t.s);
            last = m.1;
            if !self.global {
                break;
            }
        }
        if !matched {
            return t.whole();
        }
        out.push_str(&t.s[last..]);
        Value::Owned(out)
    }
}

/// JavaScript `GetSubstitution`: `$$`, `$&`, `` $` ``, `$'`, `$n` and `$nn`.
fn substitute(out: &mut String, with: &str, c: &regex::Captures<'_>, hay: &str) {
    let whole = c.get(0).map_or(0..0, |m| m.range());
    let b = with.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'$' || i + 1 == b.len() {
            let ch = with[i..].chars().next().unwrap_or('$');
            out.push(ch);
            i += ch.len_utf8();
            continue;
        }
        let (text, used): (&str, usize) = match b[i + 1] {
            b'$' => ("$", 2),
            b'&' => (&hay[whole.clone()], 2),
            b'`' => (&hay[..whole.start], 2),
            b'\'' => (&hay[whole.end..], 2),
            d @ b'1'..=b'9' => {
                let two = b
                    .get(i + 2)
                    .filter(|x| x.is_ascii_digit())
                    .map(|x| (d - b'0') * 10 + (x - b'0'));
                match two.filter(|&n| (n as usize) < c.len()) {
                    Some(n) => (c.get(n as usize).map_or("", |m| m.as_str()), 3),
                    None if ((d - b'0') as usize) < c.len() => {
                        (c.get((d - b'0') as usize).map_or("", |m| m.as_str()), 2)
                    }
                    None => (&with[i..i + 2], 2),
                }
            }
            _ => ("$", 1),
        };
        out.push_str(text);
        i += used;
    }
}

/// Applies `props` to `caps`, pairing the i-th entry with capture `$i`.
pub(crate) fn apply(props: &[CProp], caps: &Caps, ua: &str) -> Props {
    let mut out = Props::default();
    for (i, p) in props.iter().enumerate() {
        let span = caps.spans.get(i + 1).copied().flatten();
        let text = span.map(|(a, b)| Text {
            s: &ua[a..b],
            at: Some(a),
        });
        let truthy = text.filter(|t| !t.s.is_empty());
        let value = match p {
            CProp::Cap(_) => truthy.map(|t| t.whole()),
            CProp::Fixed(_, v) => Some(Value::Static(v)),
            CProp::Call(_, f) => funcs::apply(*f, text),
            CProp::Map(_, f) => truthy.and_then(|t| funcs::apply(*f, Some(t))),
            CProp::Replace(_, r, then) => truthy.and_then(|t| {
                let replaced = r.apply(t);
                match then {
                    None => Some(replaced),
                    Some(f) => {
                        let s = replaced.as_str(ua);
                        let at = match &replaced {
                            Value::Range { start, .. } => Some(*start),
                            _ => None,
                        };
                        funcs::apply(*f, Some(Text { s, at }))
                    }
                }
            }),
        };
        out.set(p.key(), value);
    }
    out
}

/// spec 02 §4.1: delete every character other than a digit or `.`, keep the part before the
/// first `.`.
pub(crate) fn majorize(version: &Value, ua: &str) -> Value {
    let s = version.as_str(ua);
    if s.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        let end = s.find('.').unwrap_or(s.len());
        let t = Text {
            s,
            at: if let Value::Range { start, .. } = version {
                Some(*start)
            } else {
                None
            },
        };
        return t.sub(0, end);
    }
    let kept: String = s
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let end = kept.find('.').unwrap_or(kept.len());
    Value::Owned(kept[..end].to_owned())
}
