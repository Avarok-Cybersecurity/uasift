//! The rule tables. Each list is in 2.0.11 order as the spec gives it; order is the contract.

mod browser_1;
mod browser_2;
mod device_1;
mod device_2;
mod device_3;
mod device_4;
mod engine_cpu;
mod ext_crawlers;
mod ext_devices;
mod ext_media;
mod ext_misc;
mod os;

use crate::reference::dsl::Group;
use crate::value::Component;

/// A table that owns rule lists. `Bots` is not one: it is composed of others (spec 02 §5.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Table {
    Builtin,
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

impl Table {
    pub(crate) const ALL: [Table; 10] = [
        Table::Builtin,
        Table::Clis,
        Table::Crawlers,
        Table::ExtraDevices,
        Table::Emails,
        Table::Fetchers,
        Table::InApps,
        Table::Libraries,
        Table::MediaPlayers,
        Table::Vehicles,
    ];
}

type Parts = &'static [&'static [Group]];

static BROWSER: Parts = &[browser_1::GROUPS, browser_2::GROUPS];
static CPU: Parts = &[engine_cpu::CPU];
static DEVICE: Parts = &[
    device_1::GROUPS,
    device_2::GROUPS,
    device_3::GROUPS,
    device_4::GROUPS,
];
static ENGINE: Parts = &[engine_cpu::ENGINE];
static OS: Parts = &[os::GROUPS];
static CLIS: Parts = &[ext_misc::CLIS];
static CRAWLERS: Parts = &[ext_crawlers::CRAWLERS];
static EXTRA_DEVICES: Parts = &[ext_devices::EXTRA_DEVICES];
static EMAILS: Parts = &[ext_misc::EMAILS];
static FETCHERS: Parts = &[ext_misc::FETCHERS];
static FETCHERS_OS: Parts = &[ext_misc::FETCHERS_OS];
static IN_APPS: Parts = &[ext_misc::IN_APPS];
static LIBRARIES: Parts = &[ext_misc::LIBRARIES];
static MEDIA_PLAYERS: Parts = &[ext_media::MEDIA_PLAYERS];
static VEHICLES: Parts = &[ext_misc::VEHICLES];

/// The ordered parts of `table`'s list for `component`; empty when the table has no such key.
pub(crate) fn groups(table: Table, component: Component) -> Parts {
    use Component as C;
    match (table, component) {
        (Table::Builtin, C::Browser) => BROWSER,
        (Table::Builtin, C::Cpu) => CPU,
        (Table::Builtin, C::Device) => DEVICE,
        (Table::Builtin, C::Engine) => ENGINE,
        (Table::Builtin, C::Os) => OS,
        (Table::Clis, C::Browser) => CLIS,
        (Table::Crawlers, C::Browser) => CRAWLERS,
        (Table::ExtraDevices, C::Device) => EXTRA_DEVICES,
        (Table::Emails, C::Browser) => EMAILS,
        (Table::Fetchers, C::Browser) => FETCHERS,
        (Table::Fetchers, C::Os) => FETCHERS_OS,
        (Table::InApps, C::Browser) => IN_APPS,
        (Table::Libraries, C::Browser) => LIBRARIES,
        (Table::MediaPlayers, C::Browser) => MEDIA_PLAYERS,
        (Table::Vehicles, C::Device) => VEHICLES,
        _ => &[],
    }
}
