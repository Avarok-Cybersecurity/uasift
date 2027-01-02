#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![doc = include_str!("../README.md")]

extern crate alloc;

mod bots;
mod functions;
mod matcher;
mod normalize;
mod parser;
mod props;
mod result;
mod scan;
mod tables;

pub use bots::{is_ai_assistant, is_ai_crawler, is_bot};
pub use normalize::MAX_LENGTH;
pub use parser::{Extension, Parser};
pub use result::{Browser, Cpu, Device, Engine, Os, Text, UserAgent};

/// Parses one user-agent string with the built-in rules.
///
/// ```
/// let ua = uasift::parse("Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:140.0) Gecko/20100101 Firefox/140.0");
/// assert_eq!(ua.browser.name.as_deref(), Some("Firefox"));
/// assert_eq!(ua.browser.major.as_deref(), Some("140"));
/// assert_eq!(ua.os.name.as_deref(), Some("Windows"));
/// assert_eq!(ua.cpu.architecture.as_deref(), Some("amd64"));
/// ```
pub fn parse(user_agent: &str) -> UserAgent<'_> {
    Parser::new(&[]).parse(user_agent)
}
