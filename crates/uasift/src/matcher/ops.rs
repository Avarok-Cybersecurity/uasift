//! Single instructions: runs of a set, back-references and the one-word look ahead.

use super::{Matcher, Saved, Scratch, Slots, NO_LIMIT, UNSET};

impl Matcher<'_> {
    /// False when the word at `pc` needs a character that is not at `at`.
    #[inline(always)]
    pub(super) fn may_start(&self, pc: usize, at: usize) -> bool {
        let word = self.code[pc];
        let next = self.text.as_bytes().get(at);
        match word & 31 {
            1 => next.is_some_and(|&b| u32::from(b) == word >> 5),
            2 => next.is_some_and(|&b| u32::from(b | 32) == word >> 5),
            _ => true,
        }
    }

    #[inline(always)]
    pub(super) fn step(&self, ok: bool, at: &mut usize) -> bool {
        *at += usize::from(ok);
        ok
    }

    #[inline(always)]
    pub(super) fn greedy(
        &self,
        pc: usize,
        arg: u32,
        at: &mut usize,
        scratch: &mut Scratch,
    ) -> bool {
        let set = &self.sets[(arg & 1023) as usize];
        let (min, max) = (arg >> 10 & 63, arg >> 16);
        let text = self.text.as_bytes();
        let (mut count, mut floor) = (0, *at);
        while count < max || max == NO_LIMIT {
            let Some(len) = set.take(text, *at) else {
                break;
            };
            *at += len;
            count += 1;
            if count == min {
                floor = *at;
            }
        }
        if count < min {
            return false;
        }
        if *at > floor {
            scratch.stack.push(Saved::Greedy {
                pc: pc as u32 + 1,
                from: floor as u32,
                at: *at as u32,
            });
        }
        true
    }

    #[inline(always)]
    pub(super) fn lazy(&self, pc: usize, arg: u32, at: &mut usize, scratch: &mut Scratch) -> bool {
        let set = &self.sets[(arg & 1023) as usize];
        let (min, max) = (arg >> 10 & 63, arg >> 16);
        for _ in 0..min {
            let Some(len) = set.take(self.text.as_bytes(), *at) else {
                return false;
            };
            *at += len;
        }
        let left = if max == NO_LIMIT { max } else { max - min };
        if left > 0 {
            scratch.stack.push(Saved::Lazy {
                pc: pc as u32 + 1,
                set: arg & 1023,
                left,
                at: *at as u32,
            });
        }
        true
    }

    /// The next shorter end of a greedy run, skipping ends after which the next word, when it is
    /// one plain character, cannot match.
    #[inline(always)]
    pub(super) fn give_back(&self, pc: usize, from: usize, at: usize) -> Option<usize> {
        let text = self.text.as_bytes();
        let word = self.code[pc];
        let (fold, want) = match word & 31 {
            1 => (0, word >> 5),
            2 => (32, word >> 5),
            _ => {
                let mut back = at.checked_sub(1).filter(|&b| b >= from)?;
                while !self.text.is_char_boundary(back) {
                    back -= 1;
                }
                return Some(back);
            }
        };
        (from..at)
            .rev()
            .find(|&i| u32::from(text[i] | fold) == want)
    }

    pub(super) fn backref(&self, group: usize, slots: &Slots, at: &mut usize) -> bool {
        let text = self.text.as_bytes();
        let (a, b) = (slots[2 * group], slots[2 * group + 1]);
        if a == UNSET || b == UNSET {
            return true;
        }
        let want = &text[a as usize..b as usize];
        let ok = text
            .get(*at..*at + want.len())
            .is_some_and(|got| got.eq_ignore_ascii_case(want));
        if ok {
            *at += want.len();
        }
        ok
    }
}
