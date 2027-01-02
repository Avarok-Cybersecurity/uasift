//! The syntax tree the JS-regex parser produces.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Perl {
    Digit,
    Word,
    Space,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ClassItem {
    Range(char, char),
    Perl(Perl, bool),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Look {
    Ahead(bool),
    Behind(bool),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum GroupKind {
    Capture,
    NonCapture,
    /// `(?-i:...)`: a uasift extension marking a case-sensitive span inside an `/i` pattern.
    CaseSensitive,
    Look(Look),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Node {
    Lit(char),
    Class {
        negated: bool,
        items: Vec<ClassItem>,
    },
    Perl(Perl, bool),
    Dot,
    Start,
    End,
    WordBoundary(bool),
    Backref(u32),
    Group {
        kind: GroupKind,
        alts: Vec<Vec<Node>>,
    },
    Repeat {
        node: Box<Node>,
        quant: String,
    },
}
