# 04: Engine rules

The engine component sets `name` and `version`. In 1.0.42 the engine map is `regexes.engine` (L800). In 2.0.11 it is almost entirely baseline.

## 1. How to read the table

- Rows are **groups in 2.0.11 order**. Within a row, regexes are tried in the order shown, and the first match decides (02 §3.1).
- `L<n>` or `1.0.42 L<n>` means "the regex on line n of 1.0.42 `src/ua-parser.js`, unchanged". Copy it from there.
- "as in 1.0.42" means the props are also unchanged. Otherwise the assignments are spelled out in the notation of 02 §6.
- Status values:
  - "baseline": the regexes and props are identical to 1.0.42, though the row may have moved;
  - "same regexes, new assignments or grouping";
  - "some regexes new or rewritten";
  - "new or rewritten".
- Patterns that are not cited by line number were written by the spec author to fit the probes (README).
- The rule IDs V2-E<n> used in the notes refer to rows of this table.

Counts: 7 groups, of which 6 are baseline and 1 are changed or new.

## 2. Ordered table

| # | Regexes, tried in order | Assignments (`$n` = capture n) | Status |
|---|---|---|---|
| 1 | L802 | as in 1.0.42 | baseline |
| 2 | L805 | as in 1.0.42 | baseline |
| 3 | L808 | as in 1.0.42 | baseline |
| 4 | L811, L812, L813, L814, L815, L817 | as in 1.0.42 | baseline |
| 5 | L819 | as in 1.0.42 | baseline |
| 6 | `/(dillo)[\/ ]([\w\.]+)/i`<br>`/(lightpanda)\/([\w\.]+)/i` | name ← $1; version ← $2 | new or rewritten |
| 7 | L822 | as in 1.0.42 | baseline |

## 3. What happened to the 1.0.42 rules that are not reused verbatim

"not present verbatim" means 2.0.11 does not behave as if that exact regex were in the list. Its job is done by a rewritten row, or it is gone.

| 1.0.42 lines | Fate in 2.0.11 |
|---|---|

## 4. Catalogue notes

### Notes on individual rules

- **V2-E1.** `dillo` takes `/` or a space before its version. `lightpanda` takes only `/`.
  - `dillo 3.0` gives `dillo` 3.0.
  - `(lightpanda 2.3.4)` gives `{}`. `Lightpanda/1.0` gives `Lightpanda` 1.0.

## 5. Agreement

Field agreement with 2.0.11 on `golden/core.jsonl.gz`. "corpus" is the 32,614 real-world, documentation and MIT-test UAs. "probe" is the 8,002 UAs the author wrote in the second probing round (`src` = `probe:<topic>`). "fuzz" is the 18,000 token-fuzz UAs (`src` = `fuzz:<seed>`). The number in brackets is the count of differing lines.

| field | set | alpha.3 (MIT) | 1.0.42 (baseline) | this specification (lab model) |
|---|---|---|---|---|
| engine.name | corpus | 99.95% (17) | 99.96% (13) | 100.00% (0) |
| engine.name | probe | 100.00% (0) | 100.00% (0) | 100.00% (0) |
| engine.name | fuzz | 99.62% (68) | 99.92% (15) | 100.00% (0) |
| engine.version | corpus | 99.95% (15) | 99.96% (13) | 100.00% (0) |
| engine.version | probe | 100.00% (0) | 100.00% (0) | 100.00% (0) |
| engine.version | fuzz | 99.81% (34) | 99.92% (15) | 100.00% (0) |

### Which changes close which gaps

Each line below is one change of the lab model relative to 1.0.42, which is one hunk of a zero-context diff. The count is the largest number of golden core lines (all 58,616) on which one field of this component becomes wrong when only that change is reverted. The fields that break are listed. Only the fields of this component are counted: the components are independent, so a break elsewhere would be an artefact of reverting a hunk out of context. The counts exclude the lines that the lab model already gets wrong (README, Agreement).

Changes with a count of 0 were motivated by probes and fuzz lines rather than by the corpus. They are kept because 2.0.11 behaves that way.

| lines broken | regex added by the change (or removed, if marked) | fields broken |
|---|---|---|

2 further changes in this component break no golden line when reverted alone.

## 6. Examples

For each changed or new row, up to three golden lines whose decisive match is that row (corpus lines first), with 2.0.11's output for this component.

**engine #6** (28 corpus UAs decided here)

- `Dillo/2.2` → `{"name":"Dillo","version":"2.2"}`
- `Dillo/0.6.4` → `{"name":"Dillo","version":"0.6.4"}`
- `Dillo/0.7.3` → `{"name":"Dillo","version":"0.7.3"}`


## Not determined

- None beyond the global note in README.
