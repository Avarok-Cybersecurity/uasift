# 01 — The interface being matched

uasift is a drop-in replacement for npm `ua-parser-js@2.0.11`. The interface is the behaviour
specification in `docs/spec/` (written clean-room from the 2.0.11 documentation, its type
declarations and black-box probes); `docs/COMPAT.md` lists every public item and how uasift
matches it.

## Surface

| Subpath | CommonJS | ESM |
|---|---|---|
| `.` | the `UAParser` function, with `UAParser.UAParser` | the named export `UAParser` only |
| `./enums` | 14 frozen enum objects (6 are aliases) | the same names |
| `./extensions` | 10 frozen extension objects | the same names |
| `./helpers` | 10 functions | the same names |
| `./bot-detection`, `./browser-detection`, `./device-detection` | 3, 4 and 2 functions | the same names |
| `bin` | `ua-parser-js` (and `uasift`) | |

## The parts that define compatibility

- **Calling forms** (spec 01 §3): `UAParser(a1, a2, a3)` with or without `new`; a1 is a UA string,
  an extension (object whose first key names a component, or an array starting with one),
  headers, or anything else, and that decides what a2 and a3 are.
- **The UA**: a string loses leading `\s` and is cut to 500 UTF-16 units; otherwise the
  `user-agent` header, then `window.navigator.userAgent`, then `""`.
- **Results** (01 §4): `IData` objects whose interface keys are own and present even when
  `undefined`; enumerable prototype methods `getItem, withClientHints, withFeatureCheck, is,
  toString, then` (components) or `getItem, withClientHints, withFeatureCheck, then` (result).
- **Extensions** (02): regex maps `[regexes, props, ...]`, precedence later-first, the first
  matching group decides a component, exact error messages.
- **Client hints** (08): headers synchronously, `navigator.userAgentData` as a Promise.
- **Helpers** (09) and **CLI** (10).

## How uasift is built against it

`js/` reproduces the surface and the object model. Built-in extension objects carry marker groups
that `js/engine.js` runs; a caller's own regex maps run in an interpreter of the documented format
(`js/regexmap.js`), interleaved with the built-ins in precedence order.

## The crate

Rust has no ua-parser-js to replace, so the crate has an interface of its own: `parse(&str)` gives
a `UserAgent` with the same twelve fields, `Parser::new(&[Extension])` the same with built-in
extensions, and `is_bot`, `is_ai_crawler` and `is_ai_assistant` answer as in `./bot-detection`.
`type` is called `kind`, because `type` is a keyword. Not in the crate: client hints, extensions of
your own, the enums and the other helpers.
