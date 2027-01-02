//! Replays `golden/extensions.jsonl.gz`: `new UAParser(<ext>)` with `setUA(ua)`.

mod common;

use uasift_rules::ExtId;

/// The extension list for a golden `ext` value, in precedence order (highest first).
pub fn exts_for(ext: &str) -> Vec<ExtId> {
    let named = |n: &str| match n {
        "Bots" => ExtId::Bots,
        "CLIs" => ExtId::Clis,
        "Crawlers" => ExtId::Crawlers,
        "ExtraDevices" => ExtId::ExtraDevices,
        "Emails" => ExtId::Emails,
        "Fetchers" => ExtId::Fetchers,
        "InApps" => ExtId::InApps,
        "Libraries" => ExtId::Libraries,
        "MediaPlayers" => ExtId::MediaPlayers,
        "Vehicles" => ExtId::Vehicles,
        other => panic!("unknown golden ext {other}"),
    };
    let array: Vec<ExtId> = match ext {
        "cli" => vec![
            ExtId::Bots,
            ExtId::Emails,
            ExtId::ExtraDevices,
            ExtId::InApps,
            ExtId::Vehicles,
        ],
        "all" => ExtId::ALL.to_vec(),
        one => vec![named(one)],
    };
    array.into_iter().rev().collect()
}

#[test]
fn extensions_golden_agrees_field_for_field() {
    let mut report = common::Report::default();
    for line in common::lines("extensions.jsonl.gz") {
        let ext = line["ext"].as_str().expect("ext").to_string();
        report.check(&ext, &line, &exts_for(&ext));
    }
    println!("{}", report.table());
    assert_eq!(report.bad_lines, 0, "\n{}", report.table());
}
