//! A parser for the subset of JavaScript (non-`u`) regular-expression syntax that the rule
//! tables use. Anything outside that subset is rejected, so a table typo fails at build time.

pub(crate) use super::node::{ClassItem, GroupKind, Look, Node, Perl};

pub(crate) fn parse(src: &str) -> Result<Vec<Vec<Node>>, String> {
    let chars: Vec<char> = src.chars().collect();
    let mut p = Parser { c: &chars, i: 0 };
    let alts = p.alternation()?;
    if p.i != chars.len() {
        return Err(format!("unbalanced ')' at {} in {src}", p.i));
    }
    Ok(alts)
}

struct Parser<'a> {
    c: &'a [char],
    i: usize,
}

impl Parser<'_> {
    fn peek(&self, off: usize) -> Option<char> {
        self.c.get(self.i + off).copied()
    }

    fn eat(&mut self, s: &str) -> bool {
        let n = s.chars().count();
        if self.c.len() >= self.i + n && self.c[self.i..self.i + n].iter().copied().eq(s.chars()) {
            self.i += n;
            return true;
        }
        false
    }

    fn alternation(&mut self) -> Result<Vec<Vec<Node>>, String> {
        let mut alts = vec![self.sequence()?];
        while self.peek(0) == Some('|') {
            self.i += 1;
            alts.push(self.sequence()?);
        }
        Ok(alts)
    }

    fn sequence(&mut self) -> Result<Vec<Node>, String> {
        let mut seq = Vec::new();
        while let Some(ch) = self.peek(0) {
            if ch == '|' || ch == ')' {
                break;
            }
            let atom = self.atom()?;
            seq.push(self.quantified(atom)?);
        }
        Ok(seq)
    }

    fn quantified(&mut self, atom: Node) -> Result<Node, String> {
        let start = self.i;
        match self.peek(0) {
            Some('*' | '+' | '?') => self.i += 1,
            Some('{') if self.brace_quantifier_len().is_some() => {
                self.i += self.brace_quantifier_len().unwrap_or(0);
            }
            _ => return Ok(atom),
        }
        if self.peek(0) == Some('?') {
            self.i += 1;
        }
        if matches!(atom, Node::Start | Node::End | Node::WordBoundary(_)) {
            return Err("quantified assertion".into());
        }
        let quant: String = self.c[start..self.i].iter().collect();
        Ok(Node::Repeat {
            node: Box::new(atom),
            quant,
        })
    }

    /// Length of a `{n}`, `{n,}` or `{n,m}` quantifier at the cursor. JS (Annex B) reads any
    /// other `{` as a literal.
    fn brace_quantifier_len(&self) -> Option<usize> {
        let rest = &self.c[self.i..];
        let close = rest.iter().position(|&c| c == '}')?;
        let body: String = rest[1..close].iter().collect();
        let mut parts = body.splitn(2, ',');
        let lo = parts.next()?;
        let ok_lo = !lo.is_empty() && lo.bytes().all(|b| b.is_ascii_digit());
        let ok_hi = parts
            .next()
            .is_none_or(|hi| hi.bytes().all(|b| b.is_ascii_digit()));
        (ok_lo && ok_hi).then_some(close + 1)
    }

    fn atom(&mut self) -> Result<Node, String> {
        let ch = self.peek(0).ok_or("unexpected end")?;
        self.i += 1;
        Ok(match ch {
            '.' => Node::Dot,
            '^' => Node::Start,
            '$' => Node::End,
            '[' => self.class()?,
            '(' => self.group()?,
            '\\' => self.escape()?,
            '*' | '+' | '?' => return Err(format!("nothing to repeat at {}", self.i)),
            other => Node::Lit(other),
        })
    }

    fn group(&mut self) -> Result<Node, String> {
        let kind = if self.eat("?:") {
            GroupKind::NonCapture
        } else if self.eat("?-i:") {
            GroupKind::CaseSensitive
        } else if self.eat("?=") {
            GroupKind::Look(Look::Ahead(true))
        } else if self.eat("?!") {
            GroupKind::Look(Look::Ahead(false))
        } else if self.eat("?<=") {
            GroupKind::Look(Look::Behind(true))
        } else if self.eat("?<!") {
            GroupKind::Look(Look::Behind(false))
        } else if self.peek(0) == Some('?') {
            return Err("unsupported group syntax".into());
        } else {
            GroupKind::Capture
        };
        let alts = self.alternation()?;
        if !self.eat(")") {
            return Err("missing ')'".into());
        }
        Ok(Node::Group { kind, alts })
    }

    fn escape(&mut self) -> Result<Node, String> {
        let ch = self.peek(0).ok_or("trailing backslash")?;
        self.i += 1;
        Ok(match ch {
            'd' | 'D' => Node::Perl(Perl::Digit, ch == 'D'),
            'w' | 'W' => Node::Perl(Perl::Word, ch == 'W'),
            's' | 'S' => Node::Perl(Perl::Space, ch == 'S'),
            'b' => Node::WordBoundary(true),
            'B' => Node::WordBoundary(false),
            '1'..='9' => Node::Backref(ch.to_digit(10).unwrap_or(0)),
            _ => Node::Lit(self.char_escape(ch)?),
        })
    }

    /// An escape that denotes one character (outside or inside a class).
    fn char_escape(&mut self, ch: char) -> Result<char, String> {
        Ok(match ch {
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'v' => '\u{b}',
            'f' => '\u{c}',
            '0' => '\0',
            'x' => self.hex(2)?,
            'u' => self.hex(4)?,
            c if c.is_ascii_alphanumeric() => return Err(format!("unsupported escape \\{c}")),
            c => c,
        })
    }

    fn hex(&mut self, n: usize) -> Result<char, String> {
        let digits: String = self
            .c
            .get(self.i..self.i + n)
            .ok_or("short hex")?
            .iter()
            .collect();
        self.i += n;
        let v = u32::from_str_radix(&digits, 16).map_err(|e| e.to_string())?;
        char::from_u32(v).ok_or_else(|| "bad hex escape".into())
    }

    fn class(&mut self) -> Result<Node, String> {
        let negated = self.eat("^");
        let mut items = Vec::new();
        loop {
            let ch = self.peek(0).ok_or("unterminated class")?;
            self.i += 1;
            if ch == ']' {
                break;
            }
            let lo = match self.class_atom(ch)? {
                ClassItem::Range(lo, _) => lo,
                perl => {
                    items.push(perl);
                    continue;
                }
            };
            if self.peek(0) == Some('-') && self.peek(1).is_some_and(|c| c != ']') {
                self.i += 1;
                let next = self.peek(0).ok_or("unterminated class")?;
                self.i += 1;
                match self.class_atom(next)? {
                    ClassItem::Range(hi, _) if hi >= lo => items.push(ClassItem::Range(lo, hi)),
                    ClassItem::Range(..) => return Err("class range out of order".into()),
                    perl => {
                        items.extend([ClassItem::Range(lo, lo), ClassItem::Range('-', '-'), perl]);
                    }
                }
            } else {
                items.push(ClassItem::Range(lo, lo));
            }
        }
        Ok(Node::Class { negated, items })
    }

    fn class_atom(&mut self, ch: char) -> Result<ClassItem, String> {
        if ch != '\\' {
            return Ok(ClassItem::Range(ch, ch));
        }
        let e = self.peek(0).ok_or("trailing backslash in class")?;
        self.i += 1;
        Ok(match e {
            'd' | 'D' => ClassItem::Perl(Perl::Digit, e == 'D'),
            'w' | 'W' => ClassItem::Perl(Perl::Word, e == 'W'),
            's' | 'S' => ClassItem::Perl(Perl::Space, e == 'S'),
            'b' => ClassItem::Range('\u{8}', '\u{8}'),
            _ => {
                let c = self.char_escape(e)?;
                ClassItem::Range(c, c)
            }
        })
    }
}
