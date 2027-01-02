//! Writes a rule's regex literal so that every supported engine reads it.

/// The literal itself, unless it uses uasift's `(?-i:...)` mark (a case-sensitive part), which
/// older engines do not know: then the `i` flag is dropped and every other letter is written in
/// both cases.
pub fn regex(literal: &str) -> Result<String, String> {
    const MARK: &str = "(?-i:";
    if !literal.contains(MARK) {
        return Ok(literal.to_string());
    }
    let body = literal
        .strip_prefix('/')
        .and_then(|s| s.strip_suffix("/i"))
        .ok_or_else(|| format!("{MARK} outside an /i pattern: {literal}"))?;
    let mut out = String::from("/");
    let mut rest = body;
    let mut class = false;
    while let Some(c) = rest.chars().next() {
        if let Some(inner) = rest.strip_prefix(MARK) {
            let (exact, after) = inner.split_once(')').ok_or("unclosed mark")?;
            out += exact;
            rest = after;
            continue;
        }
        let size = if c == '\\' { 2 } else { c.len_utf8() };
        match c {
            '[' => class = true,
            ']' => class = false,
            _ => {}
        }
        let next = rest[1..].starts_with('-') && class;
        match c {
            'a'..='z' if class && next => {
                let range = &rest[..3];
                out += &format!("{range}{}", range.to_uppercase());
                rest = &rest[3..];
                continue;
            }
            'a'..='z' if class => out += &format!("{c}{}", c.to_ascii_uppercase()),
            'a'..='z' => out += &format!("[{c}{}]", c.to_ascii_uppercase()),
            _ => out += &rest[..size],
        }
        rest = &rest[size..];
    }
    out.push('/');
    Ok(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_marked_literals_change() {
        assert_eq!(super::regex(r"/a\b[c-e]/i").unwrap(), r"/a\b[c-e]/i");
        assert_eq!(
            super::regex(r"/a\b[c-ef](?-i:Ver)\/1/i").unwrap(),
            r"/[aA]\b[c-eC-EfF]Ver\/1/"
        );
    }
}
