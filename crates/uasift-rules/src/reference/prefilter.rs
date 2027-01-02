//! Candidate selection: one Aho-Corasick pass over the UA picks the patterns that can match.
//!
//! Each pattern's filter form (see `jsre::Translated::filter_form`) yields two requirements,
//! from `regex-syntax`'s prefix extractor: the literals any match must start with, and a
//! factor, the literals one later element of the top-level concatenation must start with (so
//! one of them occurs inside any match). A pattern is a candidate when the UA holds one literal
//! of each requirement it has; a missing requirement is always met. Matching the literals ASCII
//! case-insensitively is sound for `/i` patterns and over-approximates the rest, so a pattern
//! that is not a candidate cannot match, and candidates are confirmed by the exact regex.

use aho_corasick::{AhoCorasick, MatchKind};
use regex_syntax::hir::literal::Extractor;
use regex_syntax::hir::{Hir, HirKind};
use std::collections::HashMap;

const WORDS: usize = 8;
/// The most patterns one list may hold.
pub(crate) const MAX_PATTERNS: usize = WORDS * 64;

/// A set of pattern indices.
#[derive(Clone, Copy)]
pub(crate) struct Bits([u64; WORDS]);

impl Bits {
    fn set(&mut self, i: usize) {
        self.0[i / 64] |= 1 << (i % 64);
    }

    fn and(self, other: Bits) -> Bits {
        let mut out = self;
        for (a, b) in out.0.iter_mut().zip(other.0) {
            *a &= b;
        }
        out
    }

    /// The members in ascending order.
    pub(crate) fn iter(self) -> impl Iterator<Item = usize> {
        self.0.into_iter().enumerate().flat_map(|(w, mut word)| {
            std::iter::from_fn(move || {
                (word != 0).then(|| {
                    let bit = word.trailing_zeros() as usize;
                    word &= word - 1;
                    w * 64 + bit
                })
            })
        })
    }
}

/// Which requirement a literal serves.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Need {
    Prefix,
    Factor,
}

pub(crate) struct Prefilter {
    ac: AhoCorasick,
    /// For each Aho-Corasick literal, the (pattern, requirement) pairs it stands for.
    owners: Vec<Vec<(usize, Need)>>,
    /// Patterns without a prefix requirement, and patterns without a factor requirement.
    no_prefix: Bits,
    no_factor: Bits,
}

/// A factor shorter than this is not worth its hits.
const MIN_FACTOR_LEN: usize = 3;

/// The literals every match of `hir` starts with, or `None` when there is no such set.
pub(crate) fn prefixes(hir: &Hir) -> Option<Vec<Vec<u8>>> {
    let seq = Extractor::new().extract(hir);
    let lits: Vec<Vec<u8>> = seq
        .literals()?
        .iter()
        .map(|l| l.as_bytes().to_ascii_lowercase())
        .collect();
    (!lits.is_empty() && !lits.iter().any(Vec::is_empty)).then_some(lits)
}

/// The elements every match of `hir` is a concatenation of (captures are transparent).
fn elements<'h>(hir: &'h Hir, out: &mut Vec<&'h Hir>) {
    match hir.kind() {
        HirKind::Concat(subs) => subs.iter().for_each(|h| elements(h, out)),
        HirKind::Capture(c) => elements(&c.sub, out),
        _ => out.push(hir),
    }
}

/// The best factor: the element prefix set with the longest shortest literal.
pub(crate) fn factor(hir: &Hir) -> Option<Vec<Vec<u8>>> {
    let mut parts = Vec::new();
    elements(hir, &mut parts);
    let shortest = |lits: &Vec<Vec<u8>>| lits.iter().map(Vec::len).min().unwrap_or(0);
    parts
        .into_iter()
        .skip(1)
        .filter_map(prefixes)
        .filter(|lits| shortest(lits) >= MIN_FACTOR_LEN)
        .max_by_key(|lits| (shortest(lits), usize::MAX - lits.len()))
}

impl Prefilter {
    pub(crate) fn build(forms: &[String]) -> Result<Prefilter, String> {
        if forms.len() > MAX_PATTERNS {
            return Err(format!(
                "{} patterns in one list, at most {MAX_PATTERNS}",
                forms.len()
            ));
        }
        let mut no_prefix = Bits([0; WORDS]);
        let mut no_factor = Bits([0; WORDS]);
        let mut ids: HashMap<Vec<u8>, usize> = HashMap::new();
        let mut owners: Vec<Vec<(usize, Need)>> = Vec::new();
        for (i, form) in forms.iter().enumerate() {
            let hir = regex_syntax::Parser::new()
                .parse(form)
                .map_err(|e| format!("{form}: {e}"))?;
            for (need, lits, none) in [
                (Need::Prefix, prefixes(&hir), &mut no_prefix),
                (Need::Factor, factor(&hir), &mut no_factor),
            ] {
                let Some(lits) = lits else {
                    none.set(i);
                    continue;
                };
                for lit in lits {
                    let next = owners.len();
                    let id = *ids.entry(lit).or_insert(next);
                    if id == next {
                        owners.push(Vec::new());
                    }
                    if !owners[id].contains(&(i, need)) {
                        owners[id].push((i, need));
                    }
                }
            }
        }
        let mut lits: Vec<(Vec<u8>, usize)> = ids.into_iter().collect();
        lits.sort_by_key(|(_, id)| *id);
        let ac = AhoCorasick::builder()
            .ascii_case_insensitive(true)
            .match_kind(MatchKind::Standard)
            .build(lits.iter().map(|(l, _)| l))
            .map_err(|e| e.to_string())?;
        Ok(Prefilter {
            ac,
            owners,
            no_prefix,
            no_factor,
        })
    }

    /// The patterns that can match `ua`.
    pub(crate) fn candidates(&self, ua: &str) -> Bits {
        let (mut prefix, mut factor) = (self.no_prefix, self.no_factor);
        for m in self.ac.find_overlapping_iter(ua) {
            for &(i, need) in &self.owners[m.pattern().as_usize()] {
                match need {
                    Need::Prefix => prefix.set(i),
                    Need::Factor => factor.set(i),
                }
            }
        }
        prefix.and(factor)
    }
}
