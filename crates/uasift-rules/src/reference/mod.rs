//! The regex-map engine: compiled lists, prop application and the post-steps.

pub(crate) mod compiled;
pub(crate) mod dsl;
pub(crate) mod funcs;
pub(crate) mod prefilter;
pub(crate) mod props;

use crate::rules::{self, Table};
use crate::value::{Component, Key, Props};
use compiled::CompiledList;
use std::sync::OnceLock;

type Slot = OnceLock<Option<CompiledList>>;

#[allow(clippy::declare_interior_mutable_const)]
const EMPTY: Slot = OnceLock::new();
#[allow(clippy::declare_interior_mutable_const)]
const ROW: [Slot; 5] = [EMPTY; 5];
static LISTS: [[Slot; 5]; 10] = [ROW; 10];

fn component_index(c: Component) -> usize {
    match c {
        Component::Browser => 0,
        Component::Cpu => 1,
        Component::Device => 2,
        Component::Engine => 3,
        Component::Os => 4,
    }
}

fn table_index(t: Table) -> usize {
    Table::ALL.iter().position(|&x| x == t).unwrap_or(0)
}

/// The compiled list of `table` for `component`, built on first use and kept for the process.
/// Panics on first use if a table entry does not compile: that is a defect in the static tables,
/// caught by the unit tests, never a property of the input.
pub(crate) fn list(table: Table, component: Component) -> Option<&'static CompiledList> {
    LISTS[table_index(table)][component_index(component)]
        .get_or_init(|| {
            let parts = rules::groups(table, component);
            if parts.is_empty() {
                return None;
            }
            match CompiledList::build(parts) {
                Ok(list) => Some(list),
                Err(e) => panic!("uasift rule table {table:?}/{component:?} does not compile: {e}"),
            }
        })
        .as_ref()
}

/// Runs one table's list for one component (spec 02 §3.1): the deciding group's props, or
/// `None` when no group matches.
pub(crate) fn run(table: Table, component: Component, ua: &str) -> Option<Props> {
    let (props, caps) = list(table, component)?.find(ua)?;
    Some(props::apply(props, &caps, ua))
}

/// The post-steps of a decided component: `browser.major` from `browser.version`
/// (spec 02 §4.1). Other components have none.
pub(crate) fn finish(component: Component, mut props: Props, ua: &str) -> Props {
    if component == Component::Browser {
        let major = props.get(Key::Version).map(|v| props::majorize(v, ua));
        props.set(Key::Major, major);
    }
    props
}

#[cfg(test)]
mod tests;
