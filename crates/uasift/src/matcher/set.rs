//! Character classes.

/// One character class.
pub(crate) struct Set {
    pub(crate) ascii: [u64; 2],
    /// 0 no other character, 1 every other one, 2 every one but U+2028 and U+2029,
    /// 3 JavaScript's non-ASCII white space.
    pub(crate) high: u8,
}

impl Set {
    /// Length of the character at `at` if the set holds it.
    #[inline(always)]
    pub(super) fn take(&self, text: &[u8], at: usize) -> Option<usize> {
        let b = *text.get(at)?;
        if b < 128 {
            return (self.ascii[usize::from(b >> 6)] >> (b & 63) & 1 == 1).then_some(1);
        }
        let len = match b {
            0xF0.. => 4,
            0xE0.. => 3,
            _ => 2,
        };
        let held = match self.high {
            0 => false,
            1 => true,
            2 => !matches!(text.get(at..at + 3), Some([0xE2, 0x80, 0xA8 | 0xA9])),
            _ => core::str::from_utf8(text.get(at..at + len)?)
                .is_ok_and(|s| s.chars().all(crate::functions::is_js_space)),
        };
        held.then_some(len)
    }

    /// Whether a match may start with the character at `at`.
    #[inline(always)]
    pub(super) fn starts(&self, text: &[u8], at: usize) -> bool {
        match text.get(at) {
            Some(&b) if b < 128 => self.ascii[usize::from(b >> 6)] >> (b & 63) & 1 == 1,
            Some(_) => self.high > 0,
            None => false,
        }
    }

    /// Whether the character after the one at `at` may be in the set; not looked at after a
    /// character longer than one byte.
    #[inline(always)]
    pub(super) fn follows(&self, text: &[u8], at: usize) -> bool {
        text[at] >= 128 || self.starts(text, at + 1)
    }
}
