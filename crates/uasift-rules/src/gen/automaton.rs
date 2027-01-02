//! The literal automaton: one pass over the input finds every literal that any pattern needs.
//! An Aho-Corasick automaton with all transitions resolved, over ASCII-lower-cased characters.

use std::collections::{BTreeMap, BTreeSet};

/// What finding a literal says: pattern `pattern` may match, and (for a prefix) not before the
/// literal's own start. `len` is the literal's length.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Hit {
    pub pattern: u16,
    pub factor: bool,
    pub len: u8,
}

#[derive(Default)]
pub struct Literals {
    pub map: BTreeMap<Vec<u8>, Vec<Hit>>,
}

/// Literals are cut to this many bytes: a shorter one is found wherever the whole is, and the
/// table stays small.
const MAX_LITERAL: usize = 6;
/// A requirement with more distinct literals than this is cut further, down to two bytes.
const MAX_ALTERNATIVES: usize = 48;

impl Literals {
    /// Records that `pattern` needs one of `literals`.
    pub fn add(&mut self, literals: &[Vec<u8>], pattern: usize, factor: bool) {
        let cut = |n: usize| -> BTreeSet<&[u8]> {
            literals.iter().map(|l| &l[..l.len().min(n)]).collect()
        };
        let chosen = (2..=MAX_LITERAL)
            .rev()
            .map(cut)
            .find(|set| set.len() <= MAX_ALTERNATIVES)
            .unwrap_or_else(|| cut(2));
        for literal in chosen {
            self.map.entry(literal.to_vec()).or_default().push(Hit {
                pattern: pattern as u16,
                factor,
                len: literal.len() as u8,
            });
        }
    }
}

pub struct Automaton {
    /// Character class of each ASCII code; 0 is "in no literal".
    pub class: [u8; 128],
    pub classes: usize,
    /// `next[state * classes + class]`, holding state numbers.
    pub next: Vec<u16>,
    /// Hits of each state, its suffixes' included.
    pub hits: Vec<Vec<Hit>>,
}

pub fn build(literals: &Literals) -> Automaton {
    let mut class = [0u8; 128];
    let mut classes = 1u8;
    for &b in literals.map.keys().flatten() {
        assert!(b.is_ascii() && !b.is_ascii_uppercase(), "literal byte {b}");
        if class[b as usize] == 0 {
            class[b as usize] = classes;
            classes += 1;
        }
    }
    for b in b'A'..=b'Z' {
        class[b as usize] = class[b as usize + 32];
    }
    let k = classes as usize;
    let mut next = vec![u16::MAX; k];
    let mut hits = vec![Vec::new()];
    for (lit, found) in &literals.map {
        let mut s = 0usize;
        for &b in lit {
            let slot = s * k + class[b as usize] as usize;
            if next[slot] == u16::MAX {
                next[slot] = hits.len() as u16;
                next.resize(next.len() + k, u16::MAX);
                hits.push(Vec::new());
            }
            s = next[slot] as usize;
        }
        hits[s].extend(found);
    }
    resolve(&mut next, &mut hits, k);
    Automaton {
        class,
        classes: k,
        next,
        hits,
    }
}

/// Breadth-first: fills missing transitions from the failure state and inherits its hits.
fn resolve(next: &mut [u16], hits: &mut [Vec<Hit>], k: usize) {
    let mut fail = vec![0usize; hits.len()];
    let mut queue = std::collections::VecDeque::new();
    for slot in next.iter_mut().take(k) {
        if *slot == u16::MAX {
            *slot = 0;
        } else {
            queue.push_back(*slot as usize);
        }
    }
    while let Some(s) = queue.pop_front() {
        let inherited = hits[fail[s]].clone();
        hits[s].extend(inherited);
        for c in 0..k {
            let via = next[fail[s] * k + c];
            let slot = &mut next[s * k + c];
            if *slot == u16::MAX {
                *slot = via;
            } else {
                fail[*slot as usize] = via as usize;
                queue.push_back(*slot as usize);
            }
        }
    }
}
