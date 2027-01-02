//! A rule list compiled for one-pass matching.
//!
//! A literal prefilter (`prefilter.rs`) picks, in one pass over the UA, the patterns that can
//! match. Candidates are confirmed in list order and the first confirmed one decides, which is
//! exactly "the first regex of the first group that matches" (spec 02 §3.1).

use super::dsl::Group;
use super::prefilter::Prefilter;
use super::props::CProp;
use crate::jsre;

/// The most capture groups any table pattern has, plus one for the whole match.
pub(crate) const MAX_SLOTS: usize = 10;

/// Byte spans of the captures of one match; `None` is an unmatched (undefined) group.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Caps {
    pub(crate) spans: [Option<(usize, usize)>; MAX_SLOTS],
}

enum Matcher {
    Plain(regex::Regex),
    /// A look-around pattern, with its plain guard (see `jsre::Translated::guard`): the guard
    /// rejects most inputs at regex speed, and its leftmost match start is where the exact
    /// search may begin, since every exact match is also a guard match.
    Fancy {
        guard: regex::Regex,
        re: fancy_regex::Regex,
    },
}

struct Pat {
    group: usize,
    matcher: Matcher,
}

pub(crate) struct CompiledList {
    filter: Prefilter,
    pats: Vec<Pat>,
    props: Vec<Vec<CProp>>,
}

/// Backtracking budget for look-around patterns. Inputs reaching the core are at most a few
/// kilobytes and no table pattern nests unbounded repetitions, so the budget is never reached
/// by a real or fuzzed UA (tested); if it ever were, that pattern counts as not matching rather
/// than stalling the caller.
const BACKTRACK_LIMIT: usize = 50_000_000;

impl CompiledList {
    pub(crate) fn build(groups: &[&[Group]]) -> Result<CompiledList, String> {
        let mut filter_forms = Vec::new();
        let mut pats = Vec::new();
        let mut props = Vec::new();
        for (gi, group) in groups.iter().flat_map(|part| part.iter()).enumerate() {
            if group.res.is_empty() {
                return Err(format!("group {gi} has no regex"));
            }
            for lit in group.res {
                let js = jsre::split_literal(lit)?;
                let t = jsre::translate(&js)?;
                let plain = |src: &str| regex::Regex::new(src).map_err(|e| format!("{lit}: {e}"));
                let matcher = match &t.guard {
                    Some(guard) => Matcher::Fancy {
                        guard: plain(guard)?,
                        re: fancy_regex::RegexBuilder::new(&t.exact)
                            .backtrack_limit(BACKTRACK_LIMIT)
                            .build()
                            .map_err(|e| format!("{lit}: {e}"))?,
                    },
                    None => Matcher::Plain(plain(&t.exact)?),
                };
                let slots = match &matcher {
                    Matcher::Plain(re) => re.captures_len(),
                    Matcher::Fancy { re, .. } => re.captures_len(),
                };
                if slots > MAX_SLOTS {
                    return Err(format!("{lit}: more than {} capture groups", MAX_SLOTS - 1));
                }
                filter_forms.push(t.filter_form);
                pats.push(Pat { group: gi, matcher });
            }
            props.push(
                group
                    .props
                    .iter()
                    .map(CProp::build)
                    .collect::<Result<Vec<_>, _>>()?,
            );
        }
        let filter = Prefilter::build(&filter_forms)?;
        Ok(CompiledList {
            filter,
            pats,
            props,
        })
    }

    /// The deciding group's props and the captures of its deciding regex, if any group matches.
    pub(crate) fn find(&self, ua: &str) -> Option<(&[CProp], Caps)> {
        self.filter.candidates(ua).iter().find_map(|idx| {
            let pat = &self.pats[idx];
            pat.matcher
                .captures(ua)
                .map(|caps| (&self.props[pat.group][..], caps))
        })
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.pats.len()
    }
}

impl Matcher {
    fn captures(&self, ua: &str) -> Option<Caps> {
        let mut caps = Caps {
            spans: [None; MAX_SLOTS],
        };
        match self {
            Matcher::Plain(re) => {
                let c = re.captures(ua)?;
                for (slot, m) in caps.spans.iter_mut().zip(c.iter()) {
                    *slot = m.map(|m| (m.start(), m.end()));
                }
            }
            Matcher::Fancy { guard, re } => {
                let from = guard.find(ua)?.start();
                // An exhausted backtracking budget counts as no match (see BACKTRACK_LIMIT).
                let c = re.captures_from_pos(ua, from).ok()??;
                for (slot, m) in caps.spans.iter_mut().zip(c.iter()) {
                    *slot = m.map(|m| (m.start(), m.end()));
                }
            }
        }
        Some(caps)
    }
}
