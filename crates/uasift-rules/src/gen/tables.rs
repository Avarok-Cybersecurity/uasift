//! Everything both emitters need, computed once from the rule tables.

use super::automaton::{self, Automaton, Literals};
use super::code::compile;
use super::first::leading;
use super::sets::{Set, Sets};
use crate::jsre;
use crate::reference::dsl::{Group, Prop};
use crate::reference::prefilter;
use crate::rules::{groups, Table};
use crate::value::Component;

pub struct Pattern {
    pub literal: &'static str,
    /// Offset of the pattern's code in [`Tables::code`]; jump targets are relative to it.
    pub code: usize,
    /// Set numbers of the first and second character of a match; `None`: any.
    pub first: Option<u32>,
    pub second: Option<u32>,
    pub captures: u32,
    pub backref: bool,
    /// Absent literal requirements (always met).
    pub no_prefix: bool,
    pub no_factor: bool,
}

pub struct List {
    pub(crate) table: Table,
    pub component: Component,
    pub patterns: std::ops::Range<usize>,
    /// The list's groups: how many patterns each has, and its props.
    pub(crate) groups: Vec<&'static Group>,
}

/// The lists one automaton serves: the built-in rules, or the extensions.
pub struct Family {
    pub lists: Vec<List>,
    pub patterns: std::ops::Range<usize>,
    pub literals: Literals,
    pub automaton: Automaton,
}

pub struct Tables {
    pub patterns: Vec<Pattern>,
    pub code: Vec<u32>,
    pub sets: Vec<Set>,
    pub builtin: Family,
    pub extensions: Family,
}

struct Builder {
    patterns: Vec<Pattern>,
    code: Vec<u32>,
    sets: Sets,
}

/// Compiles every rule. An error names the pattern that cannot be compiled.
pub fn build() -> Result<Tables, String> {
    let mut b = Builder {
        patterns: Vec::new(),
        code: Vec::new(),
        sets: Sets::default(),
    };
    let builtin = b.family(&[Table::Builtin])?;
    let extensions = b.family(&Table::ALL[1..])?;
    Ok(Tables {
        patterns: b.patterns,
        code: b.code,
        sets: b.sets.list,
        builtin,
        extensions,
    })
}

impl Builder {
    fn family(&mut self, tables: &[Table]) -> Result<Family, String> {
        let start = self.patterns.len();
        let mut lists = Vec::new();
        let mut literals = Literals::default();
        for &table in tables {
            for component in Component::ALL {
                let found: Vec<&'static Group> = groups(table, component)
                    .iter()
                    .flat_map(|part| part.iter())
                    .collect();
                if found.is_empty() {
                    continue;
                }
                let from = self.patterns.len();
                for lit in found.iter().flat_map(|g| g.res) {
                    self.pattern(lit, start, &mut literals)
                        .map_err(|e| format!("{e} in {lit}"))?;
                }
                lists.push(List {
                    table,
                    component,
                    patterns: from..self.patterns.len(),
                    groups: found,
                });
            }
        }
        Ok(Family {
            lists,
            patterns: start..self.patterns.len(),
            automaton: automaton::build(&literals),
            literals,
        })
    }

    fn pattern(
        &mut self,
        lit: &'static str,
        family_start: usize,
        literals: &mut Literals,
    ) -> Result<(), String> {
        let js = jsre::split_literal(lit)?;
        let alts = jsre::ast::parse(js.source)?;
        let (code, captures) = compile(&alts, js.ignore_case, &mut self.sets)?;
        let form = jsre::translate(&js)?.filter_form;
        let hir = regex_syntax::Parser::new()
            .parse(&form)
            .map_err(|e| e.to_string())?;
        let id = self.patterns.len() - family_start;
        let mut need = |found: Option<Vec<Vec<u8>>>, factor: bool| match found {
            Some(lits) if lits.iter().all(|l| l.is_ascii()) => {
                literals.add(&lits, id, factor);
                false
            }
            _ => true,
        };
        let no_prefix = need(prefilter::prefixes(&hir), false);
        let no_factor = need(prefilter::factor(&hir), true);
        let (first, second) = leading(&code, &self.sets);
        self.patterns.push(Pattern {
            literal: lit,
            code: self.code.len(),
            first: first.map(|s| self.sets.id(s)),
            second: second.map(|s| self.sets.id(s)),
            captures,
            backref: code.iter().any(|w| w & 31 == super::code::op::BACKREF),
            no_prefix,
            no_factor,
        });
        self.code.extend(code);
        Ok(())
    }
}

/// The literal of a prop's `replace` regex, if it has one.
pub(crate) fn replacement(p: &Prop) -> Option<(&'static str, &'static str)> {
    match *p {
        Prop::Replace(_, re, with) | Prop::ReplaceThen(_, re, with, _) => Some((re, with)),
        _ => None,
    }
}
