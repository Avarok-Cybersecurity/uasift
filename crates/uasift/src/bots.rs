//! Questions about bots, answered from the extension rules.

use crate::tables::bots::{AI_ASSISTANTS, AI_CRAWLERS};
use crate::{Extension, Parser};

fn listed(names: &[&str], name: Option<&str>) -> bool {
    name.is_some_and(|name| names.iter().any(|n| n.eq_ignore_ascii_case(name)))
}

/// Whether the string is a crawler's, a fetcher's, a command-line program's or an HTTP library's.
///
/// ```
/// assert!(uasift::is_bot("Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)"));
/// ```
pub fn is_bot(user_agent: &str) -> bool {
    let kind = Parser::new(&[Extension::Bots]).browser(user_agent).kind;
    listed(&["cli", "crawler", "fetcher", "library"], kind.as_deref())
}

/// Whether the string is a crawler's that collects pages for AI models or AI search: GPTBot,
/// ClaudeBot, CCBot, ...
pub fn is_ai_crawler(user_agent: &str) -> bool {
    let name = Parser::new(&[Extension::Crawlers]).browser(user_agent).name;
    listed(&AI_CRAWLERS, name.as_deref())
}

/// Whether the string is an assistant's that fetches a page for a person: ChatGPT-User,
/// Claude-User, Perplexity-User, ...
pub fn is_ai_assistant(user_agent: &str) -> bool {
    let name = Parser::new(&[Extension::Fetchers]).browser(user_agent).name;
    listed(&AI_ASSISTANTS, name.as_deref())
}
