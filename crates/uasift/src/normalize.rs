//! The input limit: what is parsed of a user-agent string.

use crate::functions::is_js_space;

/// How much of a user-agent string is read, in UTF-16 code units: 500.
pub const MAX_LENGTH: usize = 500;

/// Drops leading white space and keeps the first [`MAX_LENGTH`] UTF-16 code units. A character
/// that would be cut in half is dropped whole.
pub(crate) fn normalize(raw: &str) -> &str {
    let s = raw.trim_start_matches(is_js_space);
    if s.len() <= MAX_LENGTH {
        return s;
    }
    let mut units = 0;
    for (i, c) in s.char_indices() {
        units += c.len_utf16();
        if units > MAX_LENGTH {
            return &s[..i];
        }
    }
    s
}
