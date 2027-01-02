# 05 — Benchmark method

- **Where**: GitHub-hosted `ubuntu-24.04` runners via `.github/workflows/bench.yml`
  (`workflow_dispatch`). The runner is a shared VM; every JSON line records its CPU model (from
  `/proc/cpuinfo`), vCPU count, RAM, OS and Node version. Results are downloaded with
  `gh run download` and committed under `bench/results/<date>-github-ubuntu-24.04-x64.jsonl`.
- **Contenders, pinned**: `ua-parser-js@2.0.11` (the target), `ua-parser-js@1.0.42` (its MIT
  line), `bowser`, and `uasift` and its crate (this commit). Versions are read from the installed packages and
  written into each line.
- **Workloads**: `getResult()` over a realistic corpus (the intoli `user-agents` sample, real
  traffic weights); `getResult()` over the full public corpus (the 58,587 distinct UAs of `docs/spec/golden/core.jsonl.gz`); one modern
  desktop Chrome UA parsed repeatedly (latency); loading the package and parsing that UA once, in a process that
  has done nothing else; `getBrowser()` only; parse with all built-in
  extensions; `isBot()`.
- **Repetition**: each cell runs in 5 fresh Node processes after a warm-up; the median per-UA
  time is reported with p50 and p99 over the process medians. Outputs are checked equal to the
  target's before timing (cells where they differ say so).
- **The crate** is timed by its own example, `crates/uasift/examples/throughput.rs`, in a process
  without Node, on the same strings in the same order. It takes the median of 11 passes.
- **Charts and tables** are generated from the JSONL by `scripts/bench-charts.mjs`; CI reruns it
  and fails on any difference. No number is typed by hand.
