//! Emits Rust (`regex` / `fancy-regex`) syntax with JavaScript semantics.
//!
//! - `\w`, `\d`, `\b` are ASCII in JS; `\s` is JS's whitespace set; `.` excludes line
//!   terminators. Each becomes an explicit class, so no Unicode tables are needed.
//! - JS `/i` without `u` folds only ASCII letters against each other (a non-ASCII character
//!   never canonicalises to an ASCII one), so every ASCII letter becomes `[xX]` and every class
//!   gains the case partners of its ASCII letters before an optional negation, which is exactly
//!   JS's "canonicalise, then invert" rule. Rust's own `(?i)` would also fold `ſ`/`K` (U+212A).

use super::analyze::{count_captures, is_look};
use super::ast::{ClassItem, GroupKind, Look, Node, Perl};
use std::fmt::Write;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Target {
    /// The `regex` crate; look-around and backreferences are rejected.
    Plain,
    /// `fancy-regex`; look-around and backreferences are kept.
    Fancy,
    /// The `regex` crate, as an over-approximation: look-arounds are dropped and a
    /// backreference matches any text, so it matches wherever the exact pattern does.
    Guard,
    /// `Guard`, further widened to over-approximate the exact pattern run on the ASCII
    /// lower-cased input: every ASCII letter is written in lower case and every class is
    /// case-closed, whatever the flags (so a case-sensitive pattern is covered too).
    Filter,
}

const WORD: &str = "0-9A-Za-z_";
const SPACE: &str = "\\t\\n\\x0B\\x0C\\r \\x{A0}\\x{1680}\\x{2000}-\\x{200A}\\x{2028}\\x{2029}\\x{202F}\\x{205F}\\x{3000}\\x{FEFF}";

pub(crate) struct Emitter {
    pub(crate) target: Target,
    pub(crate) out: String,
}

impl Emitter {
    pub(crate) fn alts(&mut self, alts: &[Vec<Node>], ci: bool) -> Result<(), String> {
        for (k, seq) in alts.iter().enumerate() {
            if k > 0 {
                self.out.push('|');
            }
            for node in seq {
                self.node(node, ci)?;
            }
        }
        Ok(())
    }

    fn node(&mut self, node: &Node, ci: bool) -> Result<(), String> {
        match node {
            Node::Lit(c) => self.lit(*c, ci),
            Node::Class { negated, items } => self.class(*negated, items, ci),
            Node::Perl(p, neg) => {
                let body = perl_body(*p);
                let caret = if *neg { "^" } else { "" };
                let _ = write!(self.out, "[{caret}{body}]");
            }
            Node::Dot => self.out.push_str("[^\\n\\r\\x{2028}\\x{2029}]"),
            Node::Start => self.out.push('^'),
            Node::End => self.out.push('$'),
            Node::WordBoundary(yes) => self.boundary(*yes),
            Node::Backref(n) => match self.target {
                Target::Fancy => {
                    let _ = write!(self.out, "\\{n}");
                }
                Target::Guard | Target::Filter => self.out.push_str("(?s:.*?)"),
                Target::Plain => return Err("backreference needs fancy".into()),
            },
            Node::Group { kind, alts } => self.group(kind, alts, ci)?,
            Node::Repeat { node, quant } => {
                if is_look(node) {
                    return self.repeated_look(node, quant);
                }
                self.node(node, ci)?;
                self.out.push_str(quant);
            }
        }
        Ok(())
    }

    /// JS (Annex B) allows a quantifier on a look-ahead. With a minimum of zero, the assertion
    /// may be skipped, so the whole construct always succeeds and is dropped.
    fn repeated_look(&mut self, node: &Node, quant: &str) -> Result<(), String> {
        let may_skip = quant.starts_with('?') || quant.starts_with('*') || quant.starts_with("{0");
        if !may_skip {
            return Err("quantified look-around with a non-zero minimum".into());
        }
        if count_captures(node) > 0 {
            return Err("skippable look-around holds a capture group".into());
        }
        Ok(())
    }

    fn group(&mut self, kind: &GroupKind, alts: &[Vec<Node>], ci: bool) -> Result<(), String> {
        let (open, inner_ci) = match kind {
            GroupKind::Capture => ("(", ci),
            GroupKind::NonCapture => ("(?:", ci),
            GroupKind::CaseSensitive => ("(?:", false),
            GroupKind::Look(look) => match self.target {
                Target::Guard | Target::Filter => return Ok(()),
                Target::Plain => return Err("look-around needs fancy".into()),
                Target::Fancy => (look_open(*look), ci),
            },
        };
        self.out.push_str(open);
        self.alts(alts, inner_ci)?;
        self.out.push(')');
        Ok(())
    }

    fn boundary(&mut self, yes: bool) {
        let s = match (self.target, yes) {
            (Target::Fancy, true) => {
                "(?:(?<=[0-9A-Za-z_])(?![0-9A-Za-z_])|(?<![0-9A-Za-z_])(?=[0-9A-Za-z_]))"
            }
            (Target::Fancy, false) => {
                "(?:(?<=[0-9A-Za-z_])(?=[0-9A-Za-z_])|(?<![0-9A-Za-z_])(?![0-9A-Za-z_]))"
            }
            (_, true) => "(?-u:\\b)",
            (_, false) => "(?-u:\\B)",
        };
        self.out.push_str(s);
    }

    fn lit(&mut self, c: char, ci: bool) {
        if c.is_ascii_alphabetic() && self.target == Target::Filter {
            self.out.push(c.to_ascii_lowercase());
        } else if ci && c.is_ascii_alphabetic() {
            let _ = write!(
                self.out,
                "[{}{}]",
                c.to_ascii_lowercase(),
                c.to_ascii_uppercase()
            );
        } else if c.is_ascii_alphanumeric() || c == ' ' {
            self.out.push(c);
        } else {
            let _ = write!(self.out, "\\x{{{:X}}}", c as u32);
        }
    }

    fn class(&mut self, negated: bool, items: &[ClassItem], ci: bool) {
        if negated && !ci && self.target == Target::Filter {
            // Over lower-cased input a case-sensitive `[^a]` must still accept the `a` that was
            // an `A`; any character over-approximates it.
            self.out.push_str("[\\x{0}-\\x{10FFFF}]");
            return;
        }
        if items.is_empty() {
            // `[]` matches nothing and `[^]` matches any character in JS.
            let caret = if negated { "" } else { "^" };
            let _ = write!(self.out, "[{caret}\\x{{0}}-\\x{{10FFFF}}]");
            return;
        }
        self.out.push('[');
        if negated {
            self.out.push('^');
        }
        for item in items {
            match item {
                ClassItem::Perl(p, neg) => {
                    let caret = if *neg { "^" } else { "" };
                    let _ = write!(self.out, "[{caret}{}]", perl_body(*p));
                }
                ClassItem::Range(lo, hi) => {
                    self.range(*lo, *hi);
                    if ci || self.target == Target::Filter {
                        for (a, b) in case_partners(*lo, *hi) {
                            self.range(a, b);
                        }
                    }
                }
            }
        }
        self.out.push(']');
    }

    fn range(&mut self, lo: char, hi: char) {
        let _ = write!(self.out, "\\x{{{:X}}}", lo as u32);
        if hi != lo {
            let _ = write!(self.out, "-\\x{{{:X}}}", hi as u32);
        }
    }
}

/// The ASCII-case images of the letters in `lo..=hi`.
fn case_partners(lo: char, hi: char) -> Vec<(char, char)> {
    let mut out = Vec::new();
    for (from, to, delta) in [(b'a', b'z', -32i32), (b'A', b'Z', 32i32)] {
        let a = (lo as u32).max(from as u32);
        let b = (hi as u32).min(to as u32);
        if a <= b {
            let shift = |v: u32| char::from_u32((v as i32 + delta) as u32).unwrap_or('\0');
            out.push((shift(a), shift(b)));
        }
    }
    out
}

fn perl_body(p: Perl) -> &'static str {
    match p {
        Perl::Digit => "0-9",
        Perl::Word => WORD,
        Perl::Space => SPACE,
    }
}

fn look_open(look: Look) -> &'static str {
    match look {
        Look::Ahead(true) => "(?=",
        Look::Ahead(false) => "(?!",
        Look::Behind(true) => "(?<=",
        Look::Behind(false) => "(?<!",
    }
}
