//! The characters a match can start with and go on with, read off the compiled code. The matcher
//! looks at them before it tries a position.

use super::code::op;
use super::sets::{Set, Sets};

/// The classes of a match's first and second character, each `None` when it may be any (the
/// match may be shorter, or depends on an earlier capture).
pub fn leading(code: &[u32], sets: &Sets) -> (Option<Set>, Option<Set>) {
    let (first, after) = step(code, sets, vec![0]);
    let second = first.and_then(|_| step(code, sets, after).0);
    (first, second)
}

/// The union of the classes the words reachable from `todo` consume next, and the words that
/// follow them.
fn step(code: &[u32], sets: &Sets, mut todo: Vec<usize>) -> (Option<Set>, Vec<usize>) {
    let mut out = Set { ascii: 0, high: 0 };
    let mut seen = vec![false; code.len()];
    let mut after = Vec::new();
    while let Some(pc) = todo.pop() {
        if std::mem::replace(&mut seen[pc], true) {
            continue;
        }
        let (op, arg) = (code[pc] & 31, code[pc] >> 5);
        let one = |ascii: u128| Set { ascii, high: 0 };
        let taken = match op {
            op::BYTE => one(1 << arg),
            op::LETTER => one(1 << arg | 1 << (arg - 32)),
            op::SET => sets.list[arg as usize],
            op::GREEDY | op::LAZY => {
                if arg >> 10 & 63 == 0 {
                    todo.push(pc + 1);
                }
                // After one character of the run comes another, or the word after it.
                after.push(pc);
                sets.list[(arg & 1023) as usize]
            }
            op::SPLIT | op::SPLIT_LAZY => {
                todo.extend([pc + 1, arg as usize]);
                continue;
            }
            op::JUMP | op::AHEAD | op::NOT_AHEAD => {
                todo.push(arg as usize);
                continue;
            }
            op::SAVE | op::BOUNDARY | op::START => {
                todo.push(pc + 1);
                continue;
            }
            _ => return (None, Vec::new()),
        };
        out.ascii |= taken.ascii;
        out.high = out.high.max(u8::from(taken.high > 0));
        after.push(pc + 1);
    }
    (Some(out), after)
}
