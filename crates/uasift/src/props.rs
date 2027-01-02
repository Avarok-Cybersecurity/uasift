//! What a matched group sets: a capture, a fixed name, or a small function of a capture.

use crate::functions;
use crate::matcher::{Matcher, Scratch, Slots, UNSET};
use crate::tables::code::SETS;
use alloc::borrow::Cow;
use alloc::string::String;

/// A property of a result component.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Key {
    Name,
    Version,
    Type,
    Vendor,
    Model,
    Architecture,
}

/// A group: the number after its last pattern within the family, and its props. The i-th prop
/// reads capture i.
pub(crate) struct Group {
    pub(crate) end: u32,
    pub(crate) props: &'static [Prop],
}

pub(crate) struct Prop {
    pub(crate) key: Key,
    pub(crate) action: Action,
}

pub(crate) enum Action {
    Capture,
    Fixed(&'static str),
    /// The function also sees a missing or empty capture.
    Call(Func),
    /// A missing or empty capture sets nothing.
    Map(Func),
    Replace(&'static Replace, Option<Func>),
}

#[derive(Clone, Copy)]
pub(crate) enum Func {
    StrMap(&'static StrMap),
    Lower,
    Trim,
    WinVer,
    WebosVer,
    HbbtvVendor,
    WhatsAppOs,
}

/// Names by substring: the first entry with a needle inside the lower-cased input.
pub(crate) struct StrMap {
    pub(crate) entries: &'static [(&'static str, &'static [&'static str])],
    pub(crate) fallback: Option<&'static str>,
}

/// JavaScript's `text.replace(pattern, before + (keep ? "$1" : "") + after)`.
pub(crate) struct Replace {
    pub(crate) code: &'static [u32],
    pub(crate) global: bool,
    pub(crate) before: &'static str,
    pub(crate) keep: bool,
    pub(crate) after: &'static str,
}

/// The values one component ends up with, by [`Key`].
pub(crate) type Values<'a> = [Option<Cow<'a, str>>; 6];

pub(crate) fn apply<'a>(
    group: &Group,
    slots: &Slots,
    text: &'a str,
    scratch: &mut Scratch,
) -> Values<'a> {
    let mut out = Values::default();
    for (i, prop) in group.props.iter().enumerate() {
        let (a, b) = (slots[2 * i + 2], slots[2 * i + 3]);
        let capture = (a != UNSET && b != UNSET).then(|| &text[a as usize..b as usize]);
        let filled = capture.filter(|c| !c.is_empty());
        out[prop.key as usize] = match &prop.action {
            Action::Capture => filled.map(Cow::Borrowed),
            Action::Fixed(name) => Some(Cow::Borrowed(*name)),
            Action::Call(f) => functions::apply(*f, capture),
            Action::Map(f) => filled.and_then(|c| functions::apply(*f, Some(c))),
            Action::Replace(r, then) => filled.and_then(|c| {
                let replaced = r.apply(c, scratch);
                match (then, replaced) {
                    (None, replaced) => Some(replaced),
                    (Some(f), Cow::Borrowed(s)) => functions::apply(*f, Some(s)),
                    (Some(f), Cow::Owned(s)) => {
                        functions::apply(*f, Some(&s)).map(|v| Cow::Owned(v.into_owned()))
                    }
                }
            }),
        };
    }
    out
}

impl Replace {
    fn apply<'a>(&self, text: &'a str, scratch: &mut Scratch) -> Cow<'a, str> {
        let matcher = Matcher {
            code: self.code,
            sets: &SETS,
            text,
            memo: true,
        };
        let mut out = String::new();
        let mut done = 0;
        while let Some(slots) = matcher.find(done, (None, None), scratch) {
            let (a, b) = (slots[0] as usize, slots[1] as usize);
            out.push_str(&text[done..a]);
            out.push_str(self.before);
            if self.keep {
                out.push_str(&text[a..b]);
            }
            out.push_str(self.after);
            done = b;
            // No global pattern in the tables matches the empty string.
            if !self.global || a == b {
                return Cow::Owned(out + &text[done..]);
            }
        }
        if done == 0 {
            Cow::Borrowed(text)
        } else {
            Cow::Owned(out + &text[done..])
        }
    }
}
