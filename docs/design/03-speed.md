# 03 — Speed

**Where the time goes in the original.** From outside one can see that the time of a parse grows with
the number of rules before the one that matches: `getEngine()` is quick and `getDevice()` is slow.
That is how a list of regular expressions behaves that is tried from the top.

**What is done here instead.** One pass over the string finds which literals are in it. That leaves
about nine patterns to try of some 450 ([02](02-architecture.md)).

**What was expected and what came out.** The plan was 2.5 to 4 µs per user agent, ten times faster than
2.0.11, and releasing only if it is at least twice as fast. The [results](../../README.md#benchmarks) are
within the plan for time on most workloads; the factor depends on the machine and on the strings.

**What it costs.**

- Size: the literals are stored beside the patterns, so a browser bundle is larger than the original's. The
  README has both numbers.
- The first parse compiles the regular expressions it needs, as any JavaScript package's does.
- Extensions that you write yourself run one after the other, as in the original.

Results are not cached. A cache would make a benchmark on repeated strings look better and say nothing.

**In the crate** two more things help. For each pattern the generator stores which characters
a match can begin with, and which can follow, so most positions are passed over without starting the matcher. And
an alternative whose first character is not there is not entered.
