//! The interface's UA normalisation (spec 01 §3).

use crate::reference::funcs::is_js_space;

/// The UA length limit, in UTF-16 code units.
pub const UA_MAX_LENGTH: usize = 500;

/// Removes leading JS whitespace, then keeps the first 500 UTF-16 code units.
///
/// A character outside the BMP counts as two code units. When the 500th unit would be the
/// first half of such a pair, the pair is dropped whole: JS would keep a lone surrogate there,
/// which a Rust `&str` cannot hold and which no rule can match as part of a token.
pub fn normalize_ua(raw: &str) -> &str {
    let s = raw.trim_start_matches(is_js_space);
    let mut units = 0;
    for (i, c) in s.char_indices() {
        units += c.len_utf16();
        if units > UA_MAX_LENGTH {
            return &s[..i];
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::normalize_ua;

    #[test]
    fn trims_leading_js_whitespace_only() {
        assert_eq!(normalize_ua(" \u{FEFF}\u{A0}x  "), "x  ");
        assert_eq!(
            normalize_ua("\u{85}x"),
            "\u{85}x",
            "NEL is not JS whitespace"
        );
    }

    #[test]
    fn cuts_at_500_utf16_units_after_trimming() {
        let long = format!("  {}", "a".repeat(600));
        assert_eq!(normalize_ua(&long).len(), 500);
        let astral = format!("{}\u{1F600}", "a".repeat(499));
        assert_eq!(normalize_ua(&astral), "a".repeat(499));
        let fits = format!("{}\u{1F600}", "a".repeat(498));
        assert_eq!(normalize_ua(&fits), fits);
    }
}
