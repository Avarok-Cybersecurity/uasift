//! Turns the rule tables into the two shipped forms: static tables for the `uasift` crate and a
//! module of native regular expressions for the npm package. Both are committed and CI fails when
//! `cargo run -p uasift-rules --bin gen -- --check` finds one that is out of date.

mod automaton;
mod code;
mod first;
mod js;
mod js_regex;
mod rust;
mod rust_rules;
mod sets;
mod tables;

pub use js::javascript;
pub use rust::rust_files;
pub use tables::{build, Tables};
