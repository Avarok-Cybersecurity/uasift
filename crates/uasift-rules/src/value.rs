//! Result values: byte ranges into the UA, or strings the core produced.

/// The five result components, in the `IResult` key order of the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Component {
    Browser,
    Cpu,
    Device,
    Engine,
    Os,
}

impl Component {
    pub const ALL: [Component; 5] = [
        Component::Browser,
        Component::Cpu,
        Component::Device,
        Component::Engine,
        Component::Os,
    ];
}

/// A property key a built-in rule can set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    Name,
    Version,
    Major,
    Type,
    Vendor,
    Model,
    Architecture,
}

impl Key {
    pub const ALL: [Key; 7] = [
        Key::Name,
        Key::Version,
        Key::Major,
        Key::Type,
        Key::Vendor,
        Key::Model,
        Key::Architecture,
    ];

    /// The property name used by the interface (`"name"`, `"architecture"`, ...).
    pub fn as_str(self) -> &'static str {
        match self {
            Key::Name => "name",
            Key::Version => "version",
            Key::Major => "major",
            Key::Type => "type",
            Key::Vendor => "vendor",
            Key::Model => "model",
            Key::Architecture => "architecture",
        }
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// One property value.
///
/// `Range` holds byte offsets into the UA the value was parsed from. Both offsets always lie on
/// `char` boundaries, so `&ua[start..end]` never panics for that UA.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Range { start: usize, end: usize },
    Static(&'static str),
    Owned(String),
}

impl Value {
    /// The text of the value. `ua` must be the string the value was parsed from.
    pub fn as_str<'a>(&'a self, ua: &'a str) -> &'a str {
        match self {
            Value::Range { start, end } => &ua[*start..*end],
            Value::Static(s) => s,
            Value::Owned(s) => s,
        }
    }
}

/// The properties a component ended up with. A key that is absent is `undefined` in the
/// interface; an empty string is a present value and differs from absent.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Props {
    slots: [Option<Value>; 7],
}

impl Props {
    pub fn get(&self, key: Key) -> Option<&Value> {
        self.slots[key.index()].as_ref()
    }

    pub fn set(&mut self, key: Key, value: Option<Value>) {
        self.slots[key.index()] = value;
    }

    /// The text of `key`, if present. `ua` must be the string the props were parsed from.
    pub fn text<'a>(&'a self, key: Key, ua: &'a str) -> Option<&'a str> {
        self.get(key).map(|v| v.as_str(ua))
    }

    /// The present keys and their values, in [`Key::ALL`] order.
    pub fn iter(&self) -> impl Iterator<Item = (Key, &Value)> {
        Key::ALL
            .into_iter()
            .filter_map(|k| self.get(k).map(|v| (k, v)))
    }

    pub fn is_empty(&self) -> bool {
        self.slots.iter().all(Option::is_none)
    }
}

/// A full parse: one [`Props`] per component.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Parsed {
    pub browser: Props,
    pub cpu: Props,
    pub device: Props,
    pub engine: Props,
    pub os: Props,
}

impl Parsed {
    pub fn get(&self, component: Component) -> &Props {
        match component {
            Component::Browser => &self.browser,
            Component::Cpu => &self.cpu,
            Component::Device => &self.device,
            Component::Engine => &self.engine,
            Component::Os => &self.os,
        }
    }

    pub(crate) fn get_mut(&mut self, component: Component) -> &mut Props {
        match component {
            Component::Browser => &mut self.browser,
            Component::Cpu => &mut self.cpu,
            Component::Device => &mut self.device,
            Component::Engine => &mut self.engine,
            Component::Os => &mut self.os,
        }
    }
}
