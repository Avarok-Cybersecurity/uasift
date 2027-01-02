//! Character classes of the patterns.

use crate::jsre::ast::{ClassItem, Node, Perl};
use std::collections::HashMap;

/// One character class: the ASCII members and what it does with the rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Set {
    pub ascii: u128,
    /// 0 no other character, 1 every other character, 2 every one but U+2028 and U+2029,
    /// 3 JavaScript's non-ASCII white space.
    pub high: u8,
}

/// The classes used so far, numbered in order of first use.
#[derive(Default)]
pub struct Sets {
    pub list: Vec<Set>,
    ids: HashMap<Set, u32>,
}

impl Sets {
    pub fn id(&mut self, set: Set) -> u32 {
        *self.ids.entry(set).or_insert_with(|| {
            self.list.push(set);
            self.list.len() as u32 - 1
        })
    }
}

/// The class of a node that consumes exactly one character.
pub fn set_of(node: &Node, ci: bool) -> Result<Set, String> {
    Ok(match node {
        Node::Lit(c) if c.is_ascii() => Set {
            ascii: fold(1 << *c as u32, ci),
            high: 0,
        },
        Node::Lit(c) => return Err(format!("non-ASCII literal {c}")),
        Node::Perl(p, negated) => perl(*p, *negated)?,
        Node::Dot => Set {
            ascii: !(1 << 10 | 1 << 13),
            high: 2,
        },
        Node::Class { negated, items } => {
            let mut ascii = 0u128;
            let mut high = 0;
            for item in items {
                match item {
                    ClassItem::Range(lo, hi) if hi.is_ascii() => {
                        (*lo as u32..=*hi as u32).for_each(|c| ascii |= 1 << c);
                    }
                    ClassItem::Range(..) => return Err("non-ASCII class range".into()),
                    ClassItem::Perl(p, neg) => {
                        let s = perl(*p, *neg)?;
                        if s.high > 1 {
                            return Err("\\s inside a class".into());
                        }
                        ascii |= s.ascii;
                        high |= s.high;
                    }
                }
            }
            let ascii = fold(ascii, ci);
            if *negated {
                Set {
                    ascii: !ascii,
                    high: 1 - high,
                }
            } else {
                Set { ascii, high }
            }
        }
        _ => return Err("not a single character".into()),
    })
}

fn perl(p: Perl, negated: bool) -> Result<Set, String> {
    let ranges: &[(u8, u8)] = match p {
        Perl::Digit => &[(b'0', b'9')],
        Perl::Word => &[(b'0', b'9'), (b'A', b'Z'), (b'_', b'_'), (b'a', b'z')],
        Perl::Space => &[(9, 13), (b' ', b' ')],
    };
    let mut ascii = 0u128;
    for &(lo, hi) in ranges {
        (lo..=hi).for_each(|c| ascii |= 1 << c);
    }
    Ok(if negated {
        Set {
            ascii: !ascii,
            high: 1,
        }
    } else {
        Set {
            ascii,
            high: if p == Perl::Space { 3 } else { 0 },
        }
    })
}

fn fold(ascii: u128, ci: bool) -> u128 {
    if !ci {
        return ascii;
    }
    let upper = ((1u128 << 26) - 1) << b'A';
    let lower = upper << 32;
    ascii | (ascii & upper) << 32 | (ascii & lower) >> 32
}
