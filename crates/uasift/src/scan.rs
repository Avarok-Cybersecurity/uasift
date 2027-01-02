//! Candidate selection: one pass over the input finds the literals the patterns need, and only
//! patterns whose literals are all there are run.

use crate::matcher::{Matcher, Scratch, Slots};
use crate::props::Group;
use crate::tables::code::{CODE, PATTERNS, SETS};

/// An Aho-Corasick automaton with every transition resolved.
pub(crate) struct Automaton {
    pub(crate) class: &'static [u8; 128],
    pub(crate) classes: usize,
    pub(crate) next: &'static [u16],
    /// Index into `hits` of each state's list: its length, then one word per hit (pattern in
    /// bits 0 to 14, bit 15 set for a factor, literal length above).
    pub(crate) hits_at: &'static [u16],
    pub(crate) hits: &'static [u32],
}

/// The ordered groups of one table for one component, and its patterns' numbers.
pub(crate) struct List {
    pub(crate) from: usize,
    pub(crate) to: usize,
    pub(crate) groups: &'static [Group],
}

/// The lists one automaton serves.
pub(crate) struct Family {
    pub(crate) automaton: &'static Automaton,
    /// Number of the family's first pattern in `PATTERNS`.
    pub(crate) start: usize,
    pub(crate) no_prefix: [u64; WORDS],
    pub(crate) no_factor: [u64; WORDS],
    pub(crate) lists: &'static [List],
}

pub(crate) const WORDS: usize = 10;

/// The patterns of a family that can match one input.
pub(crate) struct Scan<'t> {
    family: &'static Family,
    text: &'t str,
    candidates: [u64; WORDS],
    /// Where each pattern's leftmost prefix literal starts.
    from: [u16; WORDS * 64],
}

impl<'t> Scan<'t> {
    pub(crate) fn new(family: &'static Family, text: &'t str) -> Scan<'t> {
        let a = family.automaton;
        let (mut prefix, mut factor) = (family.no_prefix, family.no_factor);
        let mut from = [0u16; WORDS * 64];
        let mut state = 0usize;
        for (i, &b) in text.as_bytes().iter().enumerate() {
            let class = if b < 128 { a.class[usize::from(b)] } else { 0 };
            state = usize::from(a.next[state * a.classes + usize::from(class)]);
            let at = usize::from(a.hits_at[state]);
            if at == 0 {
                continue;
            }
            for &hit in &a.hits[at + 1..=at + a.hits[at] as usize] {
                let pattern = (hit & 0x7FFF) as usize;
                let bit = 1u64 << (pattern % 64);
                if hit & 0x8000 != 0 {
                    factor[pattern / 64] |= bit;
                    continue;
                }
                let start = (i + 1 - (hit >> 16) as usize).min(usize::from(u16::MAX)) as u16;
                if prefix[pattern / 64] & bit == 0 {
                    prefix[pattern / 64] |= bit;
                    from[pattern] = start;
                } else {
                    from[pattern] = from[pattern].min(start);
                }
            }
        }
        for (p, f) in prefix.iter_mut().zip(factor) {
            *p &= f;
        }
        Scan {
            family,
            text,
            candidates: prefix,
            from,
        }
    }

    /// The first group of `list` with a matching pattern, and the match.
    pub(crate) fn find(
        &self,
        list: usize,
        scratch: &mut Scratch,
    ) -> Option<(&'static Group, Slots)> {
        let list = &self.family.lists[list];
        for word in list.from / 64..list.to.div_ceil(64) {
            let mut bits = self.candidates[word];
            while bits != 0 {
                let id = word * 64 + bits.trailing_zeros() as usize;
                bits &= bits - 1;
                if id < list.from {
                    continue;
                }
                if id >= list.to {
                    return None;
                }
                if let Some(slots) = self.run(id, scratch) {
                    let group = list.groups.partition_point(|g| g.end as usize <= id);
                    return Some((&list.groups[group], slots));
                }
            }
        }
        None
    }

    fn run(&self, id: usize, scratch: &mut Scratch) -> Option<Slots> {
        let pattern = &PATTERNS[self.family.start + id];
        let matcher = Matcher {
            code: &CODE[pattern.start as usize..pattern.end as usize],
            sets: &SETS,
            text: self.text,
            memo: !pattern.backref,
        };
        matcher.find(
            usize::from(self.from[id]),
            (
                SETS.get(usize::from(pattern.first)),
                SETS.get(usize::from(pattern.second)),
            ),
            scratch,
        )
    }
}
