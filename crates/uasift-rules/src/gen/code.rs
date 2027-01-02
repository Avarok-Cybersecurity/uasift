//! Compiles a parsed JS pattern to the matcher's instruction words (see `uasift`'s `matcher.rs`,
//! which documents the format).

use super::sets::{set_of, Sets};
use crate::jsre::ast::{GroupKind, Look, Node};

pub mod op {
    pub const MATCH: u32 = 0;
    pub const BYTE: u32 = 1;
    pub const LETTER: u32 = 2;
    pub const SET: u32 = 3;
    pub const GREEDY: u32 = 4;
    pub const LAZY: u32 = 5;
    pub const SPLIT: u32 = 6;
    pub const SPLIT_LAZY: u32 = 7;
    pub const JUMP: u32 = 8;
    pub const SAVE: u32 = 9;
    pub const BOUNDARY: u32 = 10;
    pub const START: u32 = 11;
    pub const END: u32 = 12;
    pub const AHEAD: u32 = 13;
    pub const NOT_AHEAD: u32 = 14;
    pub const BACKREF: u32 = 15;
}

const MAX_REPEAT: u32 = 511;
const MAX_MIN: u32 = 63;

pub struct Compiler<'s> {
    pub sets: &'s mut Sets,
    pub code: Vec<u32>,
    groups: u32,
}

/// Compiles `alts`; returns the code and the number of capture groups.
pub fn compile(alts: &[Vec<Node>], ci: bool, sets: &mut Sets) -> Result<(Vec<u32>, u32), String> {
    let mut c = Compiler {
        sets,
        code: Vec::new(),
        groups: 0,
    };
    c.alternation(alts, ci)?;
    c.push(op::MATCH, 0);
    Ok((c.code, c.groups))
}

impl Compiler<'_> {
    fn push(&mut self, op: u32, arg: u32) -> usize {
        self.code.push(op | arg << 5);
        self.code.len() - 1
    }

    fn patch(&mut self, at: usize) {
        self.code[at] |= (self.code.len() as u32) << 5;
    }

    fn alternation(&mut self, alts: &[Vec<Node>], ci: bool) -> Result<(), String> {
        let mut ends = Vec::new();
        for (i, seq) in alts.iter().enumerate() {
            let last = i + 1 == alts.len();
            let split = (!last).then(|| self.push(op::SPLIT, 0));
            for node in seq {
                self.node(node, ci)?;
            }
            if let Some(split) = split {
                ends.push(self.push(op::JUMP, 0));
                self.patch(split);
            }
        }
        for end in ends {
            self.patch(end);
        }
        Ok(())
    }

    fn node(&mut self, node: &Node, ci: bool) -> Result<(), String> {
        match node {
            Node::Lit(c) if !c.is_ascii() => return Err(format!("non-ASCII literal {c}")),
            Node::Lit(c) if ci && c.is_ascii_alphabetic() => {
                self.push(op::LETTER, c.to_ascii_lowercase() as u32);
            }
            Node::Lit(c) => {
                self.push(op::BYTE, *c as u32);
            }
            Node::Class { .. } | Node::Perl(..) | Node::Dot => {
                let id = self.set_of(node, ci)?;
                self.push(op::SET, id);
            }
            Node::Start => {
                self.push(op::START, 0);
            }
            Node::End => {
                self.push(op::END, 0);
            }
            Node::WordBoundary(true) => {
                self.push(op::BOUNDARY, 0);
            }
            Node::WordBoundary(false) => return Err("\\B is not supported".into()),
            Node::Backref(n) => {
                self.push(op::BACKREF, *n);
            }
            Node::Group { kind, alts } => self.group(kind, alts, ci)?,
            Node::Repeat { node, quant } => self.repeat(node, quant, ci)?,
        }
        Ok(())
    }

    fn group(&mut self, kind: &GroupKind, alts: &[Vec<Node>], ci: bool) -> Result<(), String> {
        match kind {
            GroupKind::Capture => {
                self.groups += 1;
                let n = self.groups;
                self.push(op::SAVE, 2 * n);
                self.alternation(alts, ci)?;
                self.push(op::SAVE, 2 * n + 1);
            }
            GroupKind::NonCapture => self.alternation(alts, ci)?,
            GroupKind::CaseSensitive => self.alternation(alts, false)?,
            GroupKind::Look(Look::Ahead(positive)) => {
                let op = if *positive { op::AHEAD } else { op::NOT_AHEAD };
                let at = self.push(op, 0);
                self.alternation(alts, ci)?;
                self.push(op::MATCH, 0);
                self.patch(at);
            }
            GroupKind::Look(Look::Behind(_)) => return Err("look-behind".into()),
        }
        Ok(())
    }

    fn repeat(&mut self, node: &Node, quant: &str, ci: bool) -> Result<(), String> {
        let (min, max, lazy) = bounds(quant)?;
        if crate::jsre::is_look(node) {
            // Annex B: a look-ahead that may be skipped always succeeds.
            return if min == 0 {
                Ok(())
            } else {
                Err("repeated look-ahead".into())
            };
        }
        if single(node) {
            let id = self.set_of(node, ci)?;
            let max = max.unwrap_or(MAX_REPEAT);
            if min > MAX_MIN || id > 1023 || max > MAX_REPEAT {
                return Err(format!("repeat {quant} out of range"));
            }
            let op = if lazy { op::LAZY } else { op::GREEDY };
            self.push(op, id | min << 10 | max << 16);
            return Ok(());
        }
        let split = if lazy { op::SPLIT_LAZY } else { op::SPLIT };
        let captures = crate::jsre::count_captures(node) > 0;
        if captures && max != Some(1) {
            return Err("repeated capture group".into());
        }
        for _ in 0..min {
            self.node(node, ci)?;
        }
        match max {
            Some(max) => {
                let splits: Result<Vec<usize>, String> = (min..max)
                    .map(|_| {
                        let at = self.push(split, 0);
                        self.node(node, ci).map(|()| at)
                    })
                    .collect();
                for at in splits? {
                    self.patch(at);
                }
            }
            None => return Err("unbounded repeat of a group".into()),
        }
        Ok(())
    }

    fn set_of(&mut self, node: &Node, ci: bool) -> Result<u32, String> {
        Ok(self.sets.id(set_of(node, ci)?))
    }
}

/// True for a node that consumes exactly one character.
fn single(node: &Node) -> bool {
    matches!(
        node,
        Node::Lit(_) | Node::Class { .. } | Node::Perl(..) | Node::Dot
    )
}

fn bounds(quant: &str) -> Result<(u32, Option<u32>, bool), String> {
    let lazy = quant.len() > 1 && quant.ends_with('?');
    let q = if lazy {
        &quant[..quant.len() - 1]
    } else {
        quant
    };
    let num = |s: &str| s.parse::<u32>().map_err(|e| format!("{quant}: {e}"));
    let (min, max) = match q {
        "*" => (0, None),
        "+" => (1, None),
        "?" => (0, Some(1)),
        braces => {
            let body = braces.trim_matches(['{', '}']);
            match body.split_once(',') {
                None => (num(body)?, Some(num(body)?)),
                Some((lo, "")) => (num(lo)?, None),
                Some((lo, hi)) => (num(lo)?, Some(num(hi)?)),
            }
        }
    };
    Ok((min, max, lazy))
}
