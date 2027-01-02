use super::{split_literal, translate};

/// Runs a JS literal on `hay` with the exact engine and returns capture `group`.
fn cap(lit: &str, hay: &str, group: usize) -> Option<String> {
    let t = translate(&split_literal(lit).unwrap()).unwrap();
    if t.fancy {
        let re = fancy_regex::Regex::new(&t.exact).unwrap();
        let c = re.captures(hay).unwrap()?;
        Some(c.get(group).map_or("<unset>", |m| m.as_str()).to_owned())
    } else {
        let re = regex::Regex::new(&t.exact).unwrap();
        let c = re.captures(hay)?;
        Some(c.get(group).map_or("<unset>", |m| m.as_str()).to_owned())
    }
}

fn is_match(lit: &str, hay: &str) -> bool {
    cap(lit, hay, 0).is_some()
}

fn relaxed_match(lit: &str, hay: &str) -> bool {
    let t = translate(&split_literal(lit).unwrap()).unwrap();
    regex::Regex::new(&t.filter_form)
        .unwrap()
        .is_match(&hay.to_ascii_lowercase())
}

#[test]
fn ignore_case_folds_ascii_only() {
    assert!(is_match("/abc/i", "xAbC"));
    assert!(
        !is_match("/s/i", "\u{17F}"),
        "long s must not fold to s (JS non-u /i)"
    );
    assert!(
        !is_match("/k/i", "\u{212A}"),
        "Kelvin sign must not fold to k"
    );
    assert!(!is_match("/abc/", "ABC"), "no /i flag means case-sensitive");
}

#[test]
fn negated_class_folds_before_inverting() {
    assert!(!is_match("/^[^a]$/i", "A"));
    assert!(!is_match("/^[^a]$/i", "a"));
    assert!(is_match("/^[^a]$/i", "b"));
    assert!(is_match("/^[c-y]$/i", "Q"));
}

#[test]
fn perl_classes_are_ascii() {
    assert!(!is_match(r"/^\w$/", "é"));
    assert!(
        !is_match(r"/^\d$/", "\u{663}"),
        "Arabic-Indic digit is not \\d in JS"
    );
    assert!(is_match(r"/^\s$/", "\u{A0}"));
    assert!(is_match(r"/^\s$/", "\u{FEFF}"));
    assert!(!is_match(r"/^\s$/", "\u{85}"), "NEL is not JS whitespace");
    assert!(
        is_match(r"/\bfoo/", "éfoo"),
        "é is a non-word character for JS \\b"
    );
}

#[test]
fn dot_excludes_line_terminators_only() {
    assert!(is_match("/^.$/", "é"));
    assert!(!is_match("/^.$/", "\n"));
    assert!(!is_match("/^.$/", "\u{2028}"));
    assert!(is_match("/^.$/", "\u{85}"));
}

#[test]
fn captures_land_on_char_boundaries() {
    assert_eq!(cap("/([^;]+);/", "aé;", 1).as_deref(), Some("aé"));
}

#[test]
fn skippable_lookahead_is_dropped() {
    let t = translate(&split_literal("/(?=comodo_)?dragon/i").unwrap()).unwrap();
    assert!(!t.fancy);
    assert!(is_match("/(?=comodo_)?dragon/i", "Dragon/1"));
}

#[test]
fn lookaround_runs_exactly_and_relaxes_for_the_filter() {
    let lit = "/whale(?!.+naver)/i";
    assert!(is_match(lit, "Whale/1"));
    assert!(!is_match(lit, "Whale/1 NAVER"));
    assert!(
        relaxed_match(lit, "Whale/1 NAVER"),
        "the filter form must over-approximate"
    );
}

#[test]
fn capture_numbering_survives_lookahead_with_groups() {
    let lit = r"/\b(avr32|ia64(?=;)|68k(?=\))|\barm(?=v([1-7]|[5-7]1)l?|;|eabi)|(irix|mips|sparc)(64)?\b|pa-risc)/i";
    assert_eq!(cap(lit, "x MIPS64 y", 1).as_deref(), Some("MIPS64"));
    assert_eq!(cap(lit, "x MIPS64 y", 3).as_deref(), Some("MIPS"));
}

#[test]
fn backreference_is_exact_in_fancy_and_wide_in_the_filter() {
    let lit = r"/\b; (\w+) build\/hm\1/i";
    assert!(is_match(lit, "x; 2014 build/hm2014"));
    assert!(!is_match(lit, "x; 2014 build/hm2015"));
    assert!(relaxed_match(lit, "x; 2014 build/hm2015"));
}

#[test]
fn case_sensitive_span_inside_ignore_case() {
    let lit = r"/os (?-i:Version)\/(\d+)/i";
    assert!(is_match(lit, "OS Version/26"));
    assert!(!is_match(lit, "os version/26"));
}

#[test]
fn brace_without_quantifier_is_literal() {
    assert!(is_match("/a{x/", "a{x"));
    assert!(is_match("/a{2}/", "aa"));
    assert!(!is_match("/^a{2}$/", "a{2}"));
}

#[test]
fn class_metacharacters_are_literal() {
    assert!(is_match(r"/^[\w(\.|\,)]+$/", "a.(|,"));
    assert!(is_match("/^[& ]+$/", "&& "));
    assert!(is_match(r"/^[\[]$/", "["));
}

#[test]
fn rejects_unsupported_syntax() {
    for bad in ["/(?<name>x)/", r"/\p{L}/", "/x/m", "/(x/", "/*x/"] {
        let lit = split_literal(bad);
        assert!(
            lit.is_err() || translate(&lit.unwrap()).is_err(),
            "{bad} should fail"
        );
    }
}
