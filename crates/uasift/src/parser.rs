//! The parser: which rule lists run for which component, in which order.

use crate::matcher::Scratch;
use crate::normalize::normalize;
use crate::props::{self, Values};
use crate::result::{Browser, Cpu, Device, Engine, Os, UserAgent};
use crate::scan::{Family, Scan};
use crate::tables::rules::{self, BUILTIN, EXTENSIONS};

/// A set of extra rules that run before the built-in ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Extension {
    /// [`Clis`](Self::Clis), [`Fetchers`](Self::Fetchers), [`Crawlers`](Self::Crawlers) and
    /// [`Libraries`](Self::Libraries), in this order.
    Bots,
    /// Command-line programs: curl, Wget, ...
    Clis,
    /// Search, archive and AI crawlers: Googlebot, GPTBot, ...
    Crawlers,
    /// Older and rarer phones and tablets.
    ExtraDevices,
    /// Mail programs: Thunderbird, Outlook, ...
    Emails,
    /// Fetchers that act for a person or a service: ChatGPT-User, Slackbot, WhatsApp, ...
    Fetchers,
    /// Applications with a browser inside: Slack, Notion, VS Code, ...
    InApps,
    /// HTTP libraries: axios, Go-http-client, python-requests, ...
    Libraries,
    /// Media players: VLC, AppleCoreMedia, ...
    MediaPlayers,
    /// Cars.
    Vehicles,
}

#[derive(Clone, Copy)]
enum Component {
    Browser,
    Device,
    Os,
}

impl Extension {
    fn lists(self, component: Component) -> &'static [usize] {
        use Component as C;
        match (self, component) {
            (Self::Bots, C::Browser) => &[
                rules::CLIS_BROWSER_LIST,
                rules::FETCHERS_BROWSER_LIST,
                rules::CRAWLERS_BROWSER_LIST,
                rules::LIBRARIES_BROWSER_LIST,
            ],
            (Self::Clis, C::Browser) => &[rules::CLIS_BROWSER_LIST],
            (Self::Crawlers, C::Browser) => &[rules::CRAWLERS_BROWSER_LIST],
            (Self::Emails, C::Browser) => &[rules::EMAILS_BROWSER_LIST],
            (Self::Fetchers, C::Browser) => &[rules::FETCHERS_BROWSER_LIST],
            (Self::InApps, C::Browser) => &[rules::INAPPS_BROWSER_LIST],
            (Self::Libraries, C::Browser) => &[rules::LIBRARIES_BROWSER_LIST],
            (Self::MediaPlayers, C::Browser) => &[rules::MEDIAPLAYERS_BROWSER_LIST],
            (Self::ExtraDevices, C::Device) => &[rules::EXTRADEVICES_DEVICE_LIST],
            (Self::Vehicles, C::Device) => &[rules::VEHICLES_DEVICE_LIST],
            (Self::Bots | Self::Fetchers, C::Os) => &[rules::FETCHERS_OS_LIST],
            _ => &[],
        }
    }
}

/// A parser with a fixed list of extensions. Without any, use [`parse`](crate::parse).
///
/// ```
/// use uasift::{Extension, Parser};
/// const PARSER: Parser = Parser::new(&[Extension::Bots]);
/// let ua = PARSER.parse("curl/8.9.1");
/// assert_eq!(ua.browser.name.as_deref(), Some("curl"));
/// assert_eq!(ua.browser.kind.as_deref(), Some("cli"));
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct Parser<'e> {
    extensions: &'e [Extension],
}

struct Run<'a, 'e> {
    text: &'a str,
    extensions: &'e [Extension],
    builtin: Scan<'a>,
    extra: Option<Scan<'a>>,
    scratch: Scratch,
}

impl<'e> Parser<'e> {
    /// The first extension that knows a string decides; the built-in rules come last. (In
    /// JavaScript, `new UAParser([A, B])` gives the last element precedence: pass `&[B, A]`.)
    pub const fn new(extensions: &'e [Extension]) -> Self {
        Parser { extensions }
    }

    /// Parses one user-agent string. Leading white space is dropped and at most
    /// [`MAX_LENGTH`](crate::MAX_LENGTH) UTF-16 code units are read. Never panics.
    pub fn parse<'a>(&self, user_agent: &'a str) -> UserAgent<'a> {
        let mut run = self.start(normalize(user_agent));
        UserAgent {
            browser: run
                .extended(Component::Browser, rules::BUILTIN_BROWSER_LIST)
                .into(),
            cpu: run.builtin(rules::BUILTIN_CPU_LIST).into(),
            device: run
                .extended(Component::Device, rules::BUILTIN_DEVICE_LIST)
                .into(),
            engine: run.builtin(rules::BUILTIN_ENGINE_LIST).into(),
            os: run.extended(Component::Os, rules::BUILTIN_OS_LIST).into(),
        }
    }

    /// Only the browser of [`parse`](Self::parse).
    pub fn browser<'a>(&self, user_agent: &'a str) -> Browser<'a> {
        self.start(normalize(user_agent))
            .extended(Component::Browser, rules::BUILTIN_BROWSER_LIST)
            .into()
    }

    /// Only the processor of [`parse`](Self::parse).
    pub fn cpu<'a>(&self, user_agent: &'a str) -> Cpu<'a> {
        self.start(normalize(user_agent))
            .builtin(rules::BUILTIN_CPU_LIST)
            .into()
    }

    /// Only the device of [`parse`](Self::parse).
    pub fn device<'a>(&self, user_agent: &'a str) -> Device<'a> {
        self.start(normalize(user_agent))
            .extended(Component::Device, rules::BUILTIN_DEVICE_LIST)
            .into()
    }

    /// Only the engine of [`parse`](Self::parse).
    pub fn engine<'a>(&self, user_agent: &'a str) -> Engine<'a> {
        self.start(normalize(user_agent))
            .builtin(rules::BUILTIN_ENGINE_LIST)
            .into()
    }

    /// Only the operating system of [`parse`](Self::parse).
    pub fn os<'a>(&self, user_agent: &'a str) -> Os<'a> {
        self.start(normalize(user_agent))
            .extended(Component::Os, rules::BUILTIN_OS_LIST)
            .into()
    }

    fn start<'a>(&self, text: &'a str) -> Run<'a, 'e> {
        let scan = |family: &'static Family| Scan::new(family, text);
        Run {
            text,
            extensions: self.extensions,
            builtin: scan(&BUILTIN),
            extra: (!self.extensions.is_empty()).then(|| scan(&EXTENSIONS)),
            scratch: Scratch::default(),
        }
    }
}

impl<'a> Run<'a, '_> {
    fn builtin(&mut self, list: usize) -> Values<'a> {
        match self.builtin.find(list, &mut self.scratch) {
            Some((group, slots)) => props::apply(group, &slots, self.text, &mut self.scratch),
            None => Values::default(),
        }
    }

    fn extended(&mut self, component: Component, builtin: usize) -> Values<'a> {
        if let Some(scan) = &self.extra {
            for &list in self.extensions.iter().flat_map(|e| e.lists(component)) {
                if let Some((group, slots)) = scan.find(list, &mut self.scratch) {
                    return props::apply(group, &slots, self.text, &mut self.scratch);
                }
            }
        }
        self.builtin(builtin)
    }
}
