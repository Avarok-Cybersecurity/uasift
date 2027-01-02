//! Properties over arbitrary input: no panic, and every range lies inside the UA on `char`
//! boundaries, for every source and component.

use proptest::prelude::*;
use uasift_rules::{
    finish_component, match_component, normalize_ua, parse, Component, ExtId, Props, Source, Value,
};

fn ranges_are_valid(props: &Props, ua: &str) {
    for (_, v) in props.iter() {
        if let Value::Range { start, end } = *v {
            assert!(
                start <= end && end <= ua.len(),
                "range {start}..{end} outside {ua:?}"
            );
            assert!(
                ua.is_char_boundary(start) && ua.is_char_boundary(end),
                "range {start}..{end} splits a char in {ua:?}"
            );
        }
    }
}

/// UA-like strings: tokens the rules look for, glued with punctuation and arbitrary chars.
fn ua_like() -> impl Strategy<Value = String> {
    let token = prop::sample::select(vec![
        "Mozilla/5.0 ",
        "(",
        ")",
        "; ",
        "Android 13",
        "Windows NT 10.0",
        "Mac OS X 10_15_7",
        "iPhone",
        "Chrome/120.0.0.0",
        "Safari/537.36",
        "AppleWebKit/537.36",
        "Gecko/20100101",
        "Firefox/121.0",
        "bui",
        " Build/",
        "SM-G991B",
        "curl/8.0",
        "GPTBot/1.1",
        "rv:",
        "_",
        ".",
        "/",
        " ",
        "opt/_",
        "Edg/120",
        "OPR/100",
        "whatsapp/2.1 A",
        "hbbtv/1.2.3 (",
        "crkey",
        "x86_64",
        "arm64",
        "é",
        "\u{2028}",
        "\u{1F600}",
        "ſ",
        "K",
        "Version/17.0",
        "like Gecko",
        "MSIE 10.0",
        "Trident/7.0",
    ]);
    prop::collection::vec(
        prop_oneof![
            token.prop_map(str::to_string),
            any::<char>().prop_map(String::from)
        ],
        0..40,
    )
    .prop_map(|v| v.concat())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn parse_never_panics_and_ranges_hold(raw in ua_like()) {
        let ua = normalize_ua(&raw);
        let all: Vec<ExtId> = ExtId::ALL.iter().rev().copied().collect();
        for exts in [&[][..], &all[..]] {
            let parsed = parse(ua, exts);
            for c in Component::ALL {
                ranges_are_valid(parsed.get(c), ua);
            }
        }
    }

    #[test]
    fn every_source_holds_on_any_string(raw in any::<String>()) {
        let sources = std::iter::once(Source::Default).chain(ExtId::ALL.into_iter().map(Source::Ext));
        for source in sources {
            for c in Component::ALL {
                if let Some(props) = match_component(&raw, c, source) {
                    ranges_are_valid(&props, &raw);
                    ranges_are_valid(&finish_component(c, props, &raw), &raw);
                }
            }
        }
    }

    #[test]
    fn normalize_is_a_suffix_prefix_of_the_input(raw in any::<String>()) {
        let n = normalize_ua(&raw);
        prop_assert!(raw.contains(n));
        prop_assert!(n.encode_utf16().count() <= 500);
    }
}
