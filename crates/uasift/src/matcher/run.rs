//! The instruction loop.

use super::{Matcher, Saved, Scratch, Slots, FREE_STEPS, NO_LIMIT};

impl Matcher<'_> {
    pub(super) fn run(
        &self,
        mut pc: usize,
        mut at: usize,
        memo: bool,
        slots: &mut Slots,
        scratch: &mut Scratch,
        steps: &mut u32,
    ) -> Option<usize> {
        let text = self.text.as_bytes();
        let base = scratch.stack.len();
        loop {
            *steps = steps.saturating_add(1);
            let tried = memo && *steps > FREE_STEPS && !self.fresh(pc, at, &mut scratch.seen);
            let word = self.code[pc];
            let arg = word >> 5;
            let ok = !tried
                && match word & 31 {
                    0 => return Some(at),
                    1 => self.step(text.get(at).is_some_and(|&b| u32::from(b) == arg), &mut at),
                    2 => self.step(
                        text.get(at).is_some_and(|&b| u32::from(b | 32) == arg),
                        &mut at,
                    ),
                    3 => match self.sets[arg as usize].take(text, at) {
                        Some(len) => {
                            at += len;
                            true
                        }
                        None => false,
                    },
                    4 => self.greedy(pc, arg, &mut at, scratch),
                    5 => self.lazy(pc, arg, &mut at, scratch),
                    6 => {
                        // Alternatives whose first character is not here are passed over.
                        let mut next = arg as usize;
                        loop {
                            if self.may_start(pc + 1, at) {
                                if self.may_start(next, at) {
                                    scratch.stack.push(Saved::Branch {
                                        pc: next as u32,
                                        at: at as u32,
                                    });
                                }
                                break;
                            }
                            pc = next;
                            let word = self.code[pc];
                            if word & 31 != 6 {
                                pc -= 1;
                                break;
                            }
                            next = (word >> 5) as usize;
                        }
                        true
                    }
                    7 => {
                        scratch.stack.push(Saved::Branch {
                            pc: pc as u32 + 1,
                            at: at as u32,
                        });
                        pc = arg as usize - 1;
                        true
                    }
                    8 => {
                        pc = arg as usize - 1;
                        true
                    }
                    9 => {
                        let slot = &mut slots[arg as usize];
                        scratch.stack.push(Saved::Slot {
                            slot: arg,
                            old: *slot,
                        });
                        *slot = at as u32;
                        true
                    }
                    10 => self.boundary(at),
                    11 => at == 0,
                    12 => at == text.len(),
                    op @ (13 | 14) => {
                        // A body that succeeded may be asked again, so its positions are not noted.
                        let before = scratch.stack.len();
                        let found = self.run(pc + 1, at, false, slots, scratch, steps).is_some();
                        // What is left of the body is not retried; only its captures are undone
                        // when the match backs out.
                        let mut i = before;
                        while i < scratch.stack.len() {
                            if matches!(scratch.stack[i], Saved::Slot { .. }) {
                                i += 1;
                            } else {
                                scratch.stack.remove(i);
                            }
                        }
                        pc = arg as usize - 1;
                        found == (op == 13)
                    }
                    _ => self.backref(arg as usize, slots, &mut at),
                };
            if ok {
                pc += 1;
                continue;
            }
            loop {
                if scratch.stack.len() == base {
                    return None;
                }
                match scratch.stack.pop()? {
                    Saved::Slot { slot, old } => slots[slot as usize] = old,
                    Saved::Branch { pc: p, at: a } => {
                        (pc, at) = (p as usize, a as usize);
                        break;
                    }
                    Saved::Greedy { pc: p, from, at: a } => {
                        let Some(back) = self.give_back(p as usize, from as usize, a as usize)
                        else {
                            continue;
                        };
                        if back > from as usize {
                            scratch.stack.push(Saved::Greedy {
                                pc: p,
                                from,
                                at: back as u32,
                            });
                        }
                        (pc, at) = (p as usize, back);
                        break;
                    }
                    Saved::Lazy {
                        pc: p,
                        set,
                        left,
                        at: a,
                    } => {
                        let Some(len) = self.sets[set as usize].take(text, a as usize) else {
                            continue;
                        };
                        let next = a + len as u32;
                        if left > 1 {
                            scratch.stack.push(Saved::Lazy {
                                pc: p,
                                set,
                                left: if left == NO_LIMIT { left } else { left - 1 },
                                at: next,
                            });
                        }
                        (pc, at) = (p as usize, next as usize);
                        break;
                    }
                }
            }
        }
    }
}
