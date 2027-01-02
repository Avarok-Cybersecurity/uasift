//! JavaScript regular expressions, translated once at table-build time.
//!
//! The rule tables are written as JS regex literals (`/.../i`) so that each line can be checked
//! against its source. [`translate`] turns one into Rust syntax that matches exactly what the JS
//! regex matches, with the same capture numbering.
//!
//! Look-around and backreferences: the `regex` crate cannot run them, so such a pattern is run
//! by `fancy-regex` (a backtracking engine with JS-compatible leftmost-first semantics), and its
//! relaxed form (look-arounds dropped, backreferences widened) goes into the component's
//! `RegexSet`. Dropping a look-around can only widen what matches, so the set never misses a
//! candidate; the exact pattern then confirms it. Rewriting the ~45 such patterns by hand into
//! guard code was rejected as error-prone: the translation is mechanical and tested instead.

mod analyze;
pub(crate) mod ast;
mod emit;
mod node;

pub(crate) use analyze::{count_captures, is_look};
use emit::{Emitter, Target};

/// One JS regex literal split into its source and the flags the tables use.
#[derive(Debug, Clone, Copy)]
pub(crate) struct JsLiteral<'a> {
    pub(crate) source: &'a str,
    pub(crate) ignore_case: bool,
    pub(crate) global: bool,
}

pub(crate) fn split_literal(lit: &str) -> Result<JsLiteral<'_>, String> {
    let body = lit
        .strip_prefix('/')
        .ok_or_else(|| format!("not a regex literal: {lit}"))?;
    let end = body
        .rfind('/')
        .ok_or_else(|| format!("unterminated regex literal: {lit}"))?;
    let flags = &body[end + 1..];
    if let Some(bad) = flags.chars().find(|c| !matches!(c, 'i' | 'g')) {
        return Err(format!("unsupported flag {bad} in {lit}"));
    }
    Ok(JsLiteral {
        source: &body[..end],
        ignore_case: flags.contains('i'),
        global: flags.contains('g'),
    })
}

/// A translated pattern.
#[derive(Debug, Clone)]
pub(crate) struct Translated {
    /// The exact pattern: `regex` syntax, or `fancy-regex` syntax when `fancy` is set.
    pub(crate) exact: String,
    pub(crate) fancy: bool,
    /// The prefilter form: look-arounds dropped, backreferences widened, ASCII letters
    /// in lower case and classes case-closed. It matches `ascii_lowercase(ua)` wherever `exact`
    /// matches `ua`, so the literals it must start with are necessary for `exact` to match.
    pub(crate) filter_form: String,
    /// For a fancy pattern, a plain over-approximation (look-arounds dropped, backreferences
    /// widened) that matches wherever `exact` does, starting no later.
    pub(crate) guard: Option<String>,
}

pub(crate) fn translate(lit: &JsLiteral<'_>) -> Result<Translated, String> {
    let alts = ast::parse(lit.source).map_err(|e| format!("{e} in /{}/", lit.source))?;
    let fancy = analyze::needs_fancy(&alts);
    let emit_as = |target: Target| -> Result<String, String> {
        let mut e = Emitter {
            target,
            out: String::new(),
        };
        e.alts(&alts, lit.ignore_case)
            .map_err(|err| format!("{err} in /{}/", lit.source))?;
        Ok(e.out)
    };
    let exact = emit_as(if fancy { Target::Fancy } else { Target::Plain })?;
    let guard = if fancy {
        Some(emit_as(Target::Guard)?)
    } else {
        None
    };
    Ok(Translated {
        exact,
        fancy,
        filter_form: emit_as(Target::Filter)?,
        guard,
    })
}

/// Compiles a JS literal that must not need look-around, for helpers outside the rule tables
/// (replacement patterns, detection predicates).
pub(crate) fn compile_plain(lit: &str) -> Result<regex::Regex, String> {
    let lit = split_literal(lit)?;
    let t = translate(&lit)?;
    if t.fancy {
        return Err(format!("/{}/ needs fancy-regex", lit.source));
    }
    regex::Regex::new(&t.exact).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests;
