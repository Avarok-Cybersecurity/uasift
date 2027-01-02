//! Replays the outputs recorded from ua-parser-js 2.0.11, field for field.

mod common;

use common::{extensions, lines, to_json};
use uasift::{is_ai_assistant, is_ai_crawler, is_bot, Parser};

/// Six generated strings (not real user agents) whose recorded output no rule of the
/// specification explains: docs/spec/README.md, "Residual core fuzz UAs".
fn unexplained() -> Vec<String> {
    serde_json::from_str(include_str!("../../../compat/unexplained.json"))
        .expect("a list of strings")
}

#[test]
fn core() {
    let mut count = 0;
    let mut bad = Vec::new();
    let unexplained = unexplained();
    for line in lines("core.jsonl.gz") {
        let ua = line["ua"].as_str().expect("ua");
        count += 1;
        let got = to_json(&uasift::parse(ua));
        if got != line["out"] && !unexplained.iter().any(|u| u == ua) {
            bad.push(format!("{ua}\n  want {}\n  got  {got}", line["out"]));
        }
    }
    assert_eq!(count, 58_616);
    assert!(
        bad.is_empty(),
        "{} differ:\n{}",
        bad.len(),
        bad[..bad.len().min(20)].join("\n")
    );
}

#[test]
fn with_extensions() {
    let mut count = 0;
    let mut bad = Vec::new();
    for line in lines("extensions.jsonl.gz") {
        let ua = line["ua"].as_str().expect("ua");
        let exts = extensions(line["ext"].as_str().expect("ext"));
        count += 1;
        let got = to_json(&Parser::new(&exts).parse(ua));
        if got != line["out"] {
            bad.push(format!(
                "{exts:?} {ua}\n  want {}\n  got  {got}",
                line["out"]
            ));
        }
    }
    assert_eq!(count, 93_216);
    assert!(
        bad.is_empty(),
        "{} differ:\n{}",
        bad.len(),
        bad[..bad.len().min(20)].join("\n")
    );
}

#[test]
fn bots() {
    let mut count = 0;
    for line in lines("detection.jsonl.gz").filter(|l| l["fn"] == "string") {
        let ua = line["ua"].as_str().expect("ua");
        let out = &line["out"];
        count += 1;
        assert_eq!(out["isBot"], is_bot(ua), "{ua}");
        assert_eq!(out["isAICrawler"], is_ai_crawler(ua), "{ua}");
        assert_eq!(out["isAIAssistant"], is_ai_assistant(ua), "{ua}");
    }
    assert_eq!(count, 5_985);
}
