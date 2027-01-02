# uasift — design

uasift gives the results of `ua-parser-js` 2.0.11. It is a Rust crate, and an npm package with the
original's interface. It was written from the behavioural specification in [`docs/spec/`](spec/README.md) and
from the MIT releases of the original ([NOTICE](../NOTICE)).

| Chapter | Content |
|---|---|
| [01-interface](design/01-interface.md) | the interface being matched; the table is [COMPAT.md](COMPAT.md) |
| [02-architecture](design/02-architecture.md) | one source of rules, two packages, and why no WebAssembly |
| [03-speed](design/03-speed.md) | where the time goes |
| [04-proof](design/04-proof.md) | how equal results are checked |
| [05-bench](design/05-bench.md) | benchmark method |

## In one paragraph

A user-agent parser is a long, ordered list of patterns per field. The first pattern that matches
names the browser (or system, device, engine, processor), and its captures give the version or model.
uasift keeps that order, and first finds out in one pass over the string which patterns can match at
all. For an ordinary string those are about nine of some 450.

## Rules the code follows

- The rules are in one place, and both packages are generated from it.
- The parser is a function of a string. Only `js/env.js` reads `navigator` and `window`, and only
  `js/cli.js` touches files.
- No default that the original does not have.
- No `unsafe`, no dependencies, files of at most 250 lines except generated ones, no test-only code in what ships.
