//! Writes `tables/rules.rs`: which patterns form which group, and what each group sets.

use super::code::compile;
use super::rust::HEAD;
use super::sets::Sets;
use super::tables::{replacement, Tables};
use crate::jsre;
use crate::reference::dsl::{Func, Prop, StrMap};
use crate::rules::Table;
use std::collections::HashMap;
use std::fmt::{Debug, Write};

fn bits(words: usize, set: impl Iterator<Item = usize>) -> Vec<u64> {
    let mut out = vec![0u64; words];
    set.for_each(|i| out[i / 64] |= 1 << (i % 64));
    out
}

pub(super) fn rules(t: &Tables, sets: &mut Sets) -> Result<String, String> {
    let mut out = format!(
        "{HEAD}//! Which patterns form which group, and what each group sets.\n\n\
         use crate::props::{{Action, Func, Group, Key, Prop, Replace, StrMap}};\n\
         use crate::scan::{{Family, List, WORDS}};\n\n"
    );
    let mut names = Names::default();
    for (family, name) in [(&t.builtin, "BUILTIN"), (&t.extensions, "EXTENSIONS")] {
        let start = family.patterns.start;
        for list in &family.lists {
            let id = list_name(list.table, list.component);
            let mut end = list.patterns.start - start;
            let mut body = String::new();
            for g in &list.groups {
                end += g.res.len();
                let props = names.props(g.props, sets)?;
                let _ = writeln!(body, "    Group {{ end: {end}, props: &{props} }},");
            }
            let _ = writeln!(
                out,
                "static {id}: [Group; {}] = [\n{body}];\n",
                list.groups.len()
            );
        }
        let pats = &t.patterns[family.patterns.clone()];
        let without = |f: fn(&super::tables::Pattern) -> bool| {
            bits(
                10,
                pats.iter()
                    .enumerate()
                    .filter(|(_, p)| f(p))
                    .map(|(i, _)| i),
            )
        };
        let _ = writeln!(
            out,
            "const _: () = assert!(WORDS == 10);\npub(crate) static {name}: Family = Family {{\n    \
             automaton: &super::{}::AUTOMATON,\n    start: {start},\n    no_prefix: {:?},\n    \
             no_factor: {:?},\n    lists: &[",
            name.to_lowercase(),
            without(|p| p.no_prefix),
            without(|p| p.no_factor),
        );
        if pats.len() > 640 {
            return Err(format!("{} patterns in {name}", pats.len()));
        }
        for list in &family.lists {
            let _ = writeln!(
                out,
                "        List {{ from: {}, to: {}, groups: &{} }},",
                list.patterns.start - start,
                list.patterns.end - start,
                list_name(list.table, list.component)
            );
        }
        out += "    ],\n};\n\n";
        for (i, list) in family.lists.iter().enumerate() {
            let _ = writeln!(
                out,
                "pub(crate) const {}_LIST: usize = {i};",
                list_name(list.table, list.component)
            );
        }
        out.push('\n');
    }
    out += &names.decls;
    Ok(out)
}

fn list_name(table: Table, component: impl Debug) -> String {
    format!("{table:?}_{component:?}").to_uppercase()
}

#[derive(Default)]
struct Names {
    decls: String,
    props: HashMap<String, String>,
    replaces: HashMap<String, String>,
    maps: HashMap<String, String>,
}

impl Names {
    fn props(&mut self, props: &[Prop], sets: &mut Sets) -> Result<String, String> {
        let mut body = String::new();
        for p in props {
            let replace = match replacement(p) {
                Some((re, with)) => Some(self.replace(re, with, sets)?),
                None => None,
            };
            let (key, action) = match p {
                Prop::Cap(k) => (k, "Action::Capture".to_string()),
                Prop::Fixed(k, v) => (k, format!("Action::Fixed({v:?})")),
                Prop::Call(k, f) => (k, format!("Action::Call({})", self.func(f))),
                Prop::Map(k, f) => (k, format!("Action::Map({})", self.func(f))),
                Prop::Replace(k, ..) => (
                    k,
                    format!("Action::Replace(&{}, None)", replace.unwrap_or_default()),
                ),
                Prop::ReplaceThen(k, _, _, f) => (
                    k,
                    format!(
                        "Action::Replace(&{}, Some({}))",
                        replace.unwrap_or_default(),
                        self.func(f)
                    ),
                ),
            };
            let _ = write!(
                body,
                "\n    Prop {{ key: Key::{key:?}, action: {action} }},"
            );
        }
        let n = self.props.len();
        if let Some(name) = self.props.get(&body) {
            return Ok(name.clone());
        }
        let name = format!("PROPS_{n}");
        let _ = writeln!(
            self.decls,
            "static {name}: [Prop; {}] = [{body}\n];",
            props.len()
        );
        self.props.insert(body, name.clone());
        Ok(name)
    }

    /// `replace(re, with)`, where `with` is a literal or a literal around one `$1` that is the
    /// whole match (the only forms the tables use).
    fn replace(&mut self, re: &str, with: &str, sets: &mut Sets) -> Result<String, String> {
        let js = jsre::split_literal(re)?;
        let alts = jsre::ast::parse(js.source)?;
        let (code, captures) = compile(&alts, js.ignore_case, sets)?;
        let (before, keep, after) = match with.split_once("$1") {
            Some((a, b)) if js.source == "(.+)" => (a, true, b),
            None if !with.contains('$') && captures == 0 => (with, false, ""),
            _ => return Err(format!("replacement {re} {with} has no generated form")),
        };
        let body = format!(
            "Replace {{ code: &{code:?}, global: {}, before: {before:?}, keep: {keep}, after: {after:?} }}",
            js.global
        );
        let n = self.replaces.len();
        if let Some(name) = self.replaces.get(&body) {
            return Ok(name.clone());
        }
        let name = format!("REPLACE_{n}");
        let _ = writeln!(self.decls, "static {name}: Replace = {body};");
        self.replaces.insert(body, name.clone());
        Ok(name)
    }

    fn func(&mut self, f: &Func) -> String {
        match f {
            Func::StrMap(m) => format!("Func::StrMap(&{})", self.map(m)),
            other => format!("Func::{other:?}"),
        }
    }

    fn map(&mut self, m: &'static StrMap) -> String {
        let body = format!(
            "StrMap {{ entries: &{}, fallback: {:?} }}",
            lower(m),
            m.fallback
        );
        let n = self.maps.len();
        if let Some(name) = self.maps.get(&body) {
            return name.clone();
        }
        let name = format!("MAP_{n}");
        let _ = writeln!(self.decls, "static {name}: StrMap = {body};");
        self.maps.insert(body, name.clone());
        name
    }
}

/// The map's entries with their needles in lower case, as they are compared.
fn lower(m: &StrMap) -> String {
    let rows: Vec<String> = m
        .entries
        .iter()
        .map(|(k, v)| {
            let v: Vec<String> = v.iter().map(|s| s.to_lowercase()).collect();
            format!("({k:?}, &{v:?})")
        })
        .collect();
    format!("[{}]", rows.join(", "))
}
