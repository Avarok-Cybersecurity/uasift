# uasift

Reads user-agent strings: browser, engine, operating system, device and processor, crawlers and other programs. The results are
those of the npm package ua-parser-js 2.0.11.

No dependencies, no `unsafe`, `no_std` with `alloc`, WebAssembly, Rust 1.85. MIT OR Apache-2.0.

```toml
[dependencies]
uasift = "=0.1.0"
```

```rust
let ua = uasift::parse(
    "Mozilla/5.0 (Linux; Android 16; SM-S938B) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/143.0.0.0 Mobile Safari/537.36",
);
assert_eq!(ua.browser.name.as_deref(), Some("Mobile Chrome"));
assert_eq!(ua.browser.major.as_deref(), Some("143"));
assert_eq!(ua.os.name.as_deref(), Some("Android"));
assert_eq!(ua.device.vendor.as_deref(), Some("Samsung"));
assert_eq!(ua.device.model.as_deref(), Some("SM-S938B"));
```

Crawlers, command-line programs, libraries, mail clients and cars are not in the built-in rules. Ask for them:

```rust
use uasift::{is_ai_crawler, is_bot, Extension, Parser};

let text = "Mozilla/5.0 AppleWebKit/537.36 (KHTML, like Gecko); compatible; GPTBot/1.3; +https://openai.com/gptbot";
let parser = Parser::new(&[Extension::Bots]);
let ua = parser.parse(text);
assert_eq!(ua.browser.name.as_deref(), Some("GPTBot"));
assert_eq!(ua.browser.kind.as_deref(), Some("crawler"));
assert!(is_bot(text) && is_ai_crawler(text));
```

Anyone can send any user agent. Use the result for statistics and layout, never to decide who may do something.

Only the first 500 UTF-16 code units of a string are read, as in the original. Time and memory for a hostile string are bounded.

Client hints, rules of your own and the other helpers exist only in the npm package, `@avarok/uasift`. Where the rules come from
is in the NOTICE file. Benchmarks, known differences and design: [uasift.avarok.net](https://uasift.avarok.net).
