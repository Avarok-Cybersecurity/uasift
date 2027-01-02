// One benchmark cell in a fresh process: one contender, one workload. Builds the inputs, runs
// WARMUP_PASSES untimed passes, then TIMED_PASSES timed passes, and prints one JSON object whose
// totalMs is the median timed pass. Every return value feeds a checksum that is printed, so no
// call can be optimised away.
// Usage: node bench/cell.mjs <contender> <workload> <limit | all>
import { execFileSync } from 'node:child_process';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import path from 'node:path';

const require = createRequire(import.meta.url);
const { load } = require('./contenders.cjs');
const { workload, inputs, WARMUP_PASSES, TIMED_PASSES } = require('./workloads.cjs');

const args = process.argv.slice(2);
if (args.length !== 3) throw new Error('usage: cell.mjs <contender> <workload> <limit | all>');
const [name, workloadName, limitArg] = args;
const limit = limitArg === 'all' ? null : Number(limitArg);
if (limit !== null && !(Number.isInteger(limit) && limit > 0)) throw new Error(`limit must be a positive integer or all, not ${limitArg}`);

const { op, cold } = workload(workloadName);
const uas = inputs(workloadName, limit);
const beforeLoad = process.hrtime.bigint();
const contender = load(name);
const call = contender.ops[op];
if (call === null) throw new Error(`${name} has no ${op} operation; run.mjs records this cell as not applicable`);
if (cold) {
  const out = call(uas[0]);
  const usPerUA = Number(process.hrtime.bigint() - beforeLoad) / 1e3;
  print({ usPerUA, passes: 1, checksum: out === null ? 0 : 1 });
  process.exit(0);
}
if (contender.native) {
  print(timeNative());
  process.exit(0);
}

let checksum = 0;
function pass() {
  const start = process.hrtime.bigint();
  for (const ua of uas) {
    const out = call(ua);
    checksum += out === true ? 1 : out === false ? 0 : typeof out === 'object' && out !== null ? 1 : 0;
  }
  return Number(process.hrtime.bigint() - start) / 1e6;
}

for (let i = 0; i < WARMUP_PASSES; i++) pass();
const times = Array.from({ length: TIMED_PASSES }, pass).sort((a, b) => a - b);
const totalMs = times[Math.floor(times.length / 2)];

print({ usPerUA: (totalMs * 1000) / uas.length, passes: TIMED_PASSES, checksum });

function print({ usPerUA, ...rest }) {
  console.log(JSON.stringify({
    contender: name,
    package: contender.package,
    version: contender.version,
    workload: workloadName,
    uas: uas.length,
    totalMs: (usPerUA * uas.length) / 1000,
    usPerUA,
    uasPerSecond: 1e6 / usPerUA,
    ...rest,
  }));
}

/** The crate's example reads the user agents from a file and reports the median of its passes. */
function timeNative() {
  const dir = mkdtempSync(path.join(tmpdir(), 'uasift-bench-'));
  const file = path.join(dir, 'user-agents.txt');
  writeFileSync(file, uas.map((ua) => ua.replace(/[\r\n]/g, ' ')).join('\n'));
  const said = execFileSync(contender.native, [file], { encoding: 'utf8' });
  rmSync(dir, { recursive: true });
  const [, lines, us, passes] = /^(\d+) lines, ([\d.]+) us per line, median of (\d+) passes/.exec(said);
  if (Number(lines) !== uas.length) throw new Error(`the crate read ${lines} of ${uas.length} user agents`);
  return { usPerUA: Number(us), passes: Number(passes) };
}
