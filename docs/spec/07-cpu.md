# 07: CPU rules

The CPU component sets `architecture`. In 1.0.42 the CPU map is `regexes.cpu` (L378).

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
- The rule IDs V2-C<n> used in the notes refer to rows of this table.

Counts: 10 groups, of which 8 are baseline and 2 are changed or new.

## 2. Ordered table

| # | Regexes, tried in order | Assignments (`$n` = capture n) | Status |
|---|---|---|---|
| 1 | L380 | as in 1.0.42 | baseline |
| 2 | L383, L384 | as in 1.0.42 | baseline |
| 3 | L387 | as in 1.0.42 | baseline |
| 4 | L390 | as in 1.0.42 | baseline |
| 5 | L394 | as in 1.0.42 | baseline |
| 6 | L400 | as in 1.0.42 | baseline |
| 7 | L403 | as in 1.0.42 | baseline |
| 8 | L397 | as in 1.0.42 | baseline |
| 9 | `/mc680[\dx]0/i` | architecture = "68k" | new or rewritten |
| 10 | `/osf1 alpha/i` | architecture = "alpha" | new or rewritten |

## 3. What happened to the 1.0.42 rules that are not reused verbatim

"not present verbatim" means 2.0.11 does not behave as if that exact regex were in the list. Its job is done by a rewritten row, or it is gone.

| 1.0.42 lines | Fate in 2.0.11 |
|---|---|

## 4. Catalogue notes

### Notes on individual rules

- **V2-C3, PowerPC moved.** The 1.0.42 PowerPC rule (L397) now comes after the generic group (L403, now rule 7). Any IA64, 68K, ARM, AVR32, IRIX, MIPS, SPARC or PA-RISC token therefore beats `ppc`.
  - `(PPC;) sparc` gives `sparc`. `(PPC;) arm;` gives `arm`. `ppc; i686` gives `ia32` (rule 2).
  - The rules that come before the generic group still beat it: `(i686) sparc` gives `ia32`.
- **V2-C1, V2-C2.** These are new: `mc680x0` gives `68k` and `osf1 alpha` gives `alpha`. Both come after PowerPC: `(PPC;) mc68020` gives `ppc`.

## 5. Agreement

Field agreement with 2.0.11 on `golden/core.jsonl.gz`. "corpus" is the 32,614 real-world, documentation and MIT-test UAs. "probe" is the 8,002 UAs the author wrote in the second probing round (`src` = `probe:<topic>`). "fuzz" is the 18,000 token-fuzz UAs (`src` = `fuzz:<seed>`). The number in brackets is the count of differing lines.

| field | set | alpha.3 (MIT) | 1.0.42 (baseline) | this specification (lab model) |
|---|---|---|---|---|
| cpu.architecture | corpus | 99.85% (49) | 99.98% (7) | 100.00% (0) |
| cpu.architecture | probe | 99.93% (6) | 100.00% (0) | 100.00% (0) |
| cpu.architecture | fuzz | 99.27% (132) | 99.70% (54) | 100.00% (0) |

### Which changes close which gaps

Each line below is one change of the lab model relative to 1.0.42, which is one hunk of a zero-context diff. The count is the largest number of golden core lines (all 58,616) on which one field of this component becomes wrong when only that change is reverted. The fields that break are listed. Only the fields of this component are counted: the components are independent, so a break elsewhere would be an artefact of reverting a hunk out of context. The counts exclude the lines that the lab model already gets wrong (README, Agreement).

Changes with a count of 0 were motivated by probes and fuzz lines rather than by the corpus. They are kept because 2.0.11 behaves that way.

| lines broken | regex added by the change (or removed, if marked) | fields broken |
|---|---|---|
| 1078 | `/((ppc\|powerpc)(64)?)( mac\|;\|\))/i` | cpu.architecture 1078 |

2 further changes in this component break no golden line when reverted alone.

## 6. Examples

For each changed or new row, up to three golden lines whose decisive match is that row (corpus lines first), with 2.0.11's output for this component.

**cpu #9** (5 corpus UAs decided here)

- `Arexx (AmigaVoyager/2.95; AmigaOS/MC680x0)` → `{"architecture":"68k"}`

**cpu #10** (52 corpus UAs decided here)

- `Mozilla/5.0 (X11; U; OSF1 alpha; en-US; rv:1.4) Gecko/20030903` → `{"architecture":"alpha"}`


## Not determined

- None.
