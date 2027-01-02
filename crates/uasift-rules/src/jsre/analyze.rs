//! Questions about a parsed pattern: capture counts and whether only fancy-regex can run it.

use super::ast::{GroupKind, Node};

pub(crate) fn is_look(node: &Node) -> bool {
    matches!(
        node,
        Node::Group {
            kind: GroupKind::Look(_),
            ..
        }
    )
}

pub(crate) fn count_captures(node: &Node) -> usize {
    match node {
        Node::Group { kind, alts } => {
            let own = usize::from(*kind == GroupKind::Capture);
            own + alts.iter().flatten().map(count_captures).sum::<usize>()
        }
        Node::Repeat { node, .. } => count_captures(node),
        _ => 0,
    }
}

/// True when the pattern keeps a look-around or backreference after skippable look-arounds are
/// dropped, i.e. when only `fancy-regex` can run it exactly.
pub(crate) fn needs_fancy(alts: &[Vec<Node>]) -> bool {
    alts.iter().flatten().any(node_needs_fancy)
}

fn node_needs_fancy(node: &Node) -> bool {
    match node {
        Node::Backref(_) => true,
        Node::Group {
            kind: GroupKind::Look(_),
            ..
        } => true,
        Node::Group { alts, .. } => needs_fancy(alts),
        Node::Repeat { node, .. } => !is_look(node) && node_needs_fancy(node),
        _ => false,
    }
}
