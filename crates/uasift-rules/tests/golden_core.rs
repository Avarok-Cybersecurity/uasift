//! Replays `golden/core.jsonl.gz`: `UAParser(ua)` with no extensions.

mod common;

/// The residual core fuzz UAs of docs/spec/README.md: 2.0.11's outputs for them are recorded,
/// but the spec has no rule that explains them (03 "Not determined").
const UNEXPLAINED: [&str; 6] = [
    "466_1_2) (sabayon 10.0) (instagram/vr123) ( sun4 5.0) (zalo-10.0",
    "LG-GU290f/V10f Teleca/Q7.0 Profile/MIDP-2.1 Configuration/CLDC-1.1 Novarra-Vis( opt/_r123ion/8.0",
    "Mozilla/5.0 (Windows; U; Windows NT 5.1; en-US; rv:1.0.2) Gecko/2002( opt/_11120 Netscape/7.01",
    "netcast._11lg- 17_0",
    "Mozilla/5.0 (X11; U; FreeBSD i386; en-US; rv:1.7) Gecko/200408; aix r123)07 Firefox/0.9.3",
    "6./1_2 opt/_120.0.0.02-8;10.035/v11",
];

#[test]
fn core_golden_agrees_field_for_field() {
    let mut report = common::Report::default();
    for line in common::lines("core.jsonl.gz") {
        let src = line["src"].as_str().expect("src");
        let group = src.split(':').next().expect("src prefix").to_string();
        report.check(&group, &line, &[]);
    }
    println!("{}", report.table());
    let unexpected: Vec<&String> = report
        .bad_uas
        .iter()
        .filter(|ua| !UNEXPLAINED.contains(&ua.as_str()))
        .collect();
    assert!(unexpected.is_empty(), "{unexpected:#?}\n{}", report.table());
}
