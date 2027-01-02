//! One test per rule form of spec 02 §3.1, run through the production compile/match/apply path.

use super::compiled::CompiledList;
use super::dsl::*;
use super::{finish, list, props};
use crate::rules::{self, Table};
use crate::value::{Component, Key, Props};

fn run(groups: &'static [Group], ua: &str) -> Option<Props> {
    let list = CompiledList::build(&[groups]).expect("test groups compile");
    let (p, caps) = list.find(ua)?;
    Some(props::apply(p, &caps, ua))
}

fn text(p: &Props, key: Key, ua: &str) -> Option<String> {
    p.text(key, ua).map(str::to_string)
}

#[test]
fn every_table_compiles_with_all_its_patterns() {
    for table in Table::ALL {
        for c in Component::ALL {
            let parts = rules::groups(table, c);
            let want: usize = parts
                .iter()
                .flat_map(|p| p.iter())
                .map(|g| g.res.len())
                .sum();
            assert_eq!(
                list(table, c).map_or(0, |l| l.len()),
                want,
                "{table:?}/{c:?}"
            );
        }
    }
}

#[test]
fn first_regex_of_first_matching_group_decides() {
    static G: &[Group] = &[
        g(&["/zzz/i"], &[fixed(NAME, "none")]),
        g(&["/b(x)/i", "/a(x)/i"], &[cap(NAME)]),
        g(&["/a(x)/i"], &[fixed(NAME, "later")]),
    ];
    let ua = "axbx";
    let p = run(G, ua).expect("a group matches");
    assert_eq!(
        p.get(NAME),
        Some(&crate::Value::Range { start: 3, end: 4 }),
        "group 2's first regex"
    );
    assert!(run(G, "nothing").is_none());
}

#[test]
fn plain_key_leaves_empty_and_unmatched_captures_unset() {
    static G: &[Group] = &[g(&["/a(b*)(c)?/i"], &[cap(NAME), cap(VERSION)])];
    let p = run(G, "a").expect("matches");
    assert_eq!(p.get(NAME), None, "'' is not set");
    assert_eq!(p.get(VERSION), None, "undefined is not set");
    let p = run(G, "abc").expect("matches");
    assert_eq!(text(&p, NAME, "abc").as_deref(), Some("b"));
}

#[test]
fn fixed_value_ignores_its_capture() {
    static G: &[Group] = &[g(&["/(q)/i"], &[fixed(NAME, "Fixed"), fixed(TYPE, "")])];
    let p = run(G, "q").expect("matches");
    assert_eq!(text(&p, NAME, "q").as_deref(), Some("Fixed"));
    assert_eq!(
        text(&p, TYPE, "q").as_deref(),
        Some(""),
        "a fixed '' is present"
    );
}

#[test]
fn call_form_runs_even_on_empty_or_undefined() {
    static G: &[Group] = &[g(
        &["/x( *)(y)?/i"],
        &[call(NAME, Func::Trim), call(VERSION, Func::WhatsAppOs)],
    )];
    let p = run(G, "x  ").expect("matches");
    assert_eq!(
        text(&p, NAME, "x  ").as_deref(),
        Some(""),
        "trim of '  ' is ''"
    );
    assert_eq!(
        text(&p, VERSION, "x  ").as_deref(),
        Some("iOS"),
        "fn(undefined) still runs"
    );
}

#[test]
fn map_form_skips_falsy_captures() {
    static M: StrMap = StrMap {
        entries: &[("Big", &["9"])],
        fallback: Some("Small"),
    };
    static G: &[Group] = &[g(&["/m(\\d*)/i"], &[map(NAME, Func::StrMap(&M))])];
    assert_eq!(
        run(G, "m").expect("matches").get(NAME),
        None,
        "'' is falsy: undefined"
    );
    assert_eq!(
        text(&run(G, "m19").expect("m"), NAME, "m19").as_deref(),
        Some("Big")
    );
    assert_eq!(
        text(&run(G, "m1").expect("m"), NAME, "m1").as_deref(),
        Some("Small")
    );
}

#[test]
fn replace_forms_follow_js_replace() {
    static G: &[Group] = &[g(
        &["/r(\\w*)-?(\\w+)?/i"],
        &[
            replace(NAME, "/_/g", "."),
            replace_then(VERSION, "/o/", "0", Func::Lower),
        ],
    )];
    let ua = "rA_B_C-OK";
    let p = run(G, ua).expect("matches");
    assert_eq!(
        text(&p, NAME, ua).as_deref(),
        Some("A.B.C"),
        "global replace"
    );
    assert_eq!(
        text(&p, VERSION, ua).as_deref(),
        Some("ok"),
        "case-sensitive /o/ misses: unchanged, then lower"
    );
    let p = run(G, "r-oo").expect("matches");
    assert_eq!(p.get(NAME), None, "'' is falsy: undefined");
    assert_eq!(
        text(&p, VERSION, "r-oo").as_deref(),
        Some("0o"),
        "non-global replaces once"
    );
    assert_eq!(
        run(G, "rx").expect("matches").get(VERSION),
        None,
        "undefined stays undefined"
    );
}

#[test]
fn major_is_recomputed_from_version() {
    static G: &[Group] = &[g(&["/v([\\w.]+)/i"], &[cap(VERSION)])];
    for (ua, major) in [
        ("v12.0.1", Some("12")),
        ("vabc", Some("")),
        ("v1a2.3", Some("12")),
    ] {
        let p = finish(Component::Browser, run(G, ua).expect("matches"), ua);
        assert_eq!(text(&p, Key::Major, ua).as_deref(), major, "{ua}");
    }
    let p = finish(Component::Os, run(G, "v12.0").expect("matches"), "v12.0");
    assert_eq!(p.get(Key::Major), None, "only the browser has a major");
}
