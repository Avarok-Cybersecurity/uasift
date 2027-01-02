# 02 — Architecture

```
            crates/uasift-rules            the rules, each with its source; not published
                    │
      cargo run -p uasift-rules --bin gen
           ┌────────┴─────────┐
           ▼                  ▼
 crates/uasift/src/tables   js/rules.js    generated, committed, compared in CI
           │                  │
 crate uasift (Rust)        npm @avarok/uasift (JavaScript)
```

## One source for two packages

A rule is a list of JavaScript regular expressions and what their captures are assigned to, in the
order in which they are tried. `crates/uasift-rules/src/rules/` holds all of them, with the line of
the MIT release or the chapter of the specification each one comes from. Neither package can drift
from the other: both are written by the generator, and CI fails when a committed file is not what it
writes.

## What both do with a string

1. **Cut.** Leading white space goes, and everything after 500 UTF-16 code units, as in the original.
2. **Find the candidates.** One pass over the string finds the literals of all rules (Aho-Corasick).
   For each pattern the generator has worked out a list of literals one of which every match starts
   with, and a second one that every match contains. A rule whose literals are not all there cannot match.
3. **Try the candidates in order.** Of some 450 patterns about nine are left for an ordinary string.
   The first that matches decides its component.

## The crate

`no_std` with `alloc`, no dependencies, `#![forbid(unsafe_code)]`. The automaton, the patterns and
the character classes are static tables, so nothing is compiled or allocated before the first parse.

The patterns need look-ahead and, in one place, a back-reference, and their captures have to be the ones a
JavaScript engine gives. `matcher.rs` is therefore a small backtracking matcher with those
semantics. Backtracking alone can take exponential time. After 4,096 steps on one pattern
the matcher remembers every place it has tried and never tries one twice, so the time is bounded by
the length of the pattern times the length of the string.

Results borrow from the input wherever they can (`Cow<str>`).

## The npm package

Plain JavaScript, no dependencies, no build step for its users. `rules.js` holds native regular
expressions, and the JavaScript engine does the matching.

- Nothing is built when the package is loaded. The first 32 strings are searched literal by literal;
  then the automaton is built, which takes about as long as it saves on some dozens of strings. A page
  that parses its own user agent once never pays for it.
- `parse.js`, `result.js` and `parser.js` make the objects of the interface, `client-hints.js` reads
  the headers, and only `env.js` touches `navigator` and `window`.

### Why not WebAssembly

An earlier version of this package was the Rust code in WebAssembly. Measured on one machine with the current
tables and 10,100 user agents: entering and leaving the module costs 0.1 µs, so that is no obstacle. The parse
inside took 15 µs, and with the strings handed back 18 µs. The same rules as native regular
expressions took 5.6 µs for the finished objects. V8 compiles regular expressions to machine code, which a
matcher inside WebAssembly cannot do. The module would also have been 75 KB compressed. So the npm package is JavaScript, and the
crate is for programs in Rust.
