//! The rule tables of uasift, a drop-in replacement for `ua-parser-js@2.0.11`, in one place.
//!
//! `gen` turns them into what ships: the static tables of the `uasift` crate and `js/rules.js`
//! of the npm package (`cargo run -p uasift-rules --bin gen`). The rest of this crate is a
//! second, slower engine over the `regex` crate. It is not published; the tests of `uasift`
//! compare every result with it on random inputs.
//!
//! ## Provenance
//!
//! Rules cited `L<n>` are copied from ua-parser-js 1.0.42 `src/ua-parser.js` (MIT, Copyright ©
//! 2012-2025 Faisal Salman). The extension objects start from ua-parser-js 2.0.0-alpha.3 (MIT).
//! Every other rule comes from the clean-room specification in `docs/spec/`.

#![forbid(unsafe_code)]

mod bots;
pub mod gen;
mod jsre;
mod normalize;
mod reference;
mod rules;
mod value;

pub use normalize::normalize_ua;
pub use value::{Component, Key, Parsed, Props, Value};

use rules::Table;

/// The ten built-in extensions, in the export order of `ua-parser-js/extensions`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExtId {
    Bots,
    Clis,
    Crawlers,
    ExtraDevices,
    Emails,
    Fetchers,
    InApps,
    Libraries,
    MediaPlayers,
    Vehicles,
}

impl ExtId {
    pub const ALL: [ExtId; 10] = [
        ExtId::Bots,
        ExtId::Clis,
        ExtId::Crawlers,
        ExtId::ExtraDevices,
        ExtId::Emails,
        ExtId::Fetchers,
        ExtId::InApps,
        ExtId::Libraries,
        ExtId::MediaPlayers,
        ExtId::Vehicles,
    ];

    /// The tables this extension runs for `component`, in order. `Bots` is the composite of
    /// spec 02 §5.1: the CLIs, Fetchers, Crawlers and Libraries browser groups, and the
    /// Fetchers `os` groups.
    fn tables(self, component: Component) -> &'static [Table] {
        match (self, component) {
            (ExtId::Bots, Component::Browser) => &[
                Table::Clis,
                Table::Fetchers,
                Table::Crawlers,
                Table::Libraries,
            ],
            (ExtId::Bots, Component::Os) => &[Table::Fetchers],
            (ExtId::Bots, _) => &[],
            (ExtId::Clis, _) => &[Table::Clis],
            (ExtId::Crawlers, _) => &[Table::Crawlers],
            (ExtId::ExtraDevices, _) => &[Table::ExtraDevices],
            (ExtId::Emails, _) => &[Table::Emails],
            (ExtId::Fetchers, _) => &[Table::Fetchers],
            (ExtId::InApps, _) => &[Table::InApps],
            (ExtId::Libraries, _) => &[Table::Libraries],
            (ExtId::MediaPlayers, _) => &[Table::MediaPlayers],
            (ExtId::Vehicles, _) => &[Table::Vehicles],
        }
    }
}

/// Where a component's groups come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Source {
    /// The built-in rule tables (spec 03-07).
    Default,
    /// One built-in extension (spec 02 §5-6).
    Ext(ExtId),
}

/// Runs one source's ordered groups for one component; see the crate documentation.
pub fn match_component(ua: &str, component: Component, source: Source) -> Option<Props> {
    match source {
        Source::Default => reference::run(Table::Builtin, component, ua),
        Source::Ext(ext) => ext
            .tables(component)
            .iter()
            .find_map(|&t| reference::run(t, component, ua)),
    }
}

/// The post-steps of a decided component; see the crate documentation.
pub fn finish_component(component: Component, props: Props, ua: &str) -> Props {
    reference::finish(component, props, ua)
}

/// Parses all five components; see the crate documentation.
pub fn parse(ua: &str, exts: &[ExtId]) -> Parsed {
    let mut out = Parsed::default();
    for component in Component::ALL {
        if let Some(props) = parse_component(ua, component, exts) {
            *out.get_mut(component) = props;
        }
    }
    out
}

/// Decides and finishes one component; see the crate documentation.
pub fn parse_component(ua: &str, component: Component, exts: &[ExtId]) -> Option<Props> {
    let decided = exts
        .iter()
        .find_map(|&e| match_component(ua, component, Source::Ext(e)))
        .or_else(|| match_component(ua, component, Source::Default))?;
    Some(finish_component(component, decided, ua))
}
