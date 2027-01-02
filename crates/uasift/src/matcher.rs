//! A backtracking matcher with JavaScript's semantics for the patterns in `tables/code.rs`.
//!
//! A pattern is a list of `u32` words: an operation in the low five bits and an argument above.
//!
//! | op | name | argument | effect |
//! |---|---|---|---|
//! | 0 | match | | the pattern (or look-ahead body) has matched |
//! | 1 | byte | character | that character |
//! | 2 | letter | lower-case letter | that letter in either case |
//! | 3 | set | set number | one character of the set |
//! | 4, 5 | greedy, lazy | set, minimum `<< 10`, maximum `<< 16` (511: no limit) | a run of the set |
//! | 6, 7 | split, split lazy | target | try the next word first, or the target first |
//! | 8 | jump | target | |
//! | 9 | save | slot | record the position |
//! | 10, 11, 12 | boundary, start, end | | `\b`, `^`, `$` |
//! | 13, 14 | ahead, not ahead | continuation | run the body that follows as a look-ahead |
//! | 15 | backref | group | the text of that group again, ASCII case-insensitively |
//!
//! Work is bounded: after [`FREE_STEPS`] steps on one pattern the matcher notes every
//! (word, position) pair it has tried and never tries one twice, so the time grows with
//! the pattern's length times the input's and not exponentially.

mod ops;
mod run;
mod set;

use alloc::vec::Vec;
pub(crate) use set::Set;

/// One pattern: its words in `CODE`, and the sets of a match's first and second character
/// (`u16::MAX`: any character, or none).
pub(crate) struct Pattern {
    pub(crate) start: u32,
    pub(crate) end: u32,
    pub(crate) first: u16,
    pub(crate) second: u16,
    pub(crate) backref: bool,
}

/// Group positions: `slots[2n]..slots[2n + 1]` is group `n`; [`UNSET`] when it took no part.
pub(crate) type Slots = [u32; 20];
pub(crate) const UNSET: u32 = u32::MAX;
const NO_LIMIT: u32 = 511;
/// Steps a pattern may take before the matcher starts remembering where it has been.
const FREE_STEPS: u32 = 4096;

enum Saved {
    Branch {
        pc: u32,
        at: u32,
    },
    Greedy {
        pc: u32,
        from: u32,
        at: u32,
    },
    Lazy {
        pc: u32,
        set: u32,
        left: u32,
        at: u32,
    },
    Slot {
        slot: u32,
        old: u32,
    },
}

/// Buffers reused between patterns.
#[derive(Default)]
pub(crate) struct Scratch {
    stack: Vec<Saved>,
    seen: Vec<u64>,
}

pub(crate) struct Matcher<'t> {
    pub(crate) code: &'t [u32],
    pub(crate) sets: &'t [Set],
    pub(crate) text: &'t str,
    /// Whether tried positions may be remembered: not for a pattern with a back-reference, whose
    /// outcome depends on more than the position.
    pub(crate) memo: bool,
}

fn is_word(b: Option<&u8>) -> bool {
    b.is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
}

impl Matcher<'_> {
    /// The leftmost match that starts at `from` or later.
    pub(crate) fn find(
        &self,
        from: usize,
        leading: (Option<&Set>, Option<&Set>),
        scratch: &mut Scratch,
    ) -> Option<Slots> {
        let text = self.text.as_bytes();
        let mut steps = 0;
        scratch.seen.clear();
        let (first, second) = leading;
        let boundary = self.code[0] & 31 == 10;
        for at in from..=text.len() {
            if first.is_some_and(|f| !f.starts(text, at))
                || second.is_some_and(|s| !s.follows(text, at))
                || boundary && !self.boundary(at)
                || !self.text.is_char_boundary(at)
            {
                continue;
            }
            let mut slots = [UNSET; 20];
            scratch.stack.clear();
            if let Some(end) = self.run(0, at, self.memo, &mut slots, scratch, &mut steps) {
                slots[0] = at as u32;
                slots[1] = end as u32;
                return Some(slots);
            }
        }
        None
    }

    #[inline(always)]
    fn boundary(&self, at: usize) -> bool {
        let text = self.text.as_bytes();
        is_word(text.get(at)) != is_word(at.checked_sub(1).and_then(|i| text.get(i)))
    }

    /// Notes `(pc, at)`; false when it was tried before, so trying it again cannot help.
    fn fresh(&self, pc: usize, at: usize, seen: &mut Vec<u64>) -> bool {
        let width = self.text.len() + 1;
        if seen.is_empty() {
            seen.resize((self.code.len() * width).div_ceil(64), 0);
        }
        let bit = pc * width + at;
        let fresh = seen[bit / 64] >> (bit % 64) & 1 == 0;
        seen[bit / 64] |= 1 << (bit % 64);
        fresh
    }
}
