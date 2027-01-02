// Runs the benchmark. First checks every drop-in contender's output against ua-parser-js 2.0.11
// on every input of every workload (field-exact), then measures each cell in --reps fresh
// processes (bench/cell.mjs) and writes one JSON line per process to
// bench/results/<YYYY-MM-DD>-<label>.jsonl. A cell a library cannot run (no such call) gets one
// line with applicable:false instead of timings. Before each process it waits while the 1-minute
// load average is above --max-load, and records the load it started at.
// Usage: node bench/run.mjs --label <name> --max-load <n> [--reps 5] [--limit <n>]
//        [--only <workload,...>] [--contenders <name,...>] [--allow-missing]
//   --limit keeps the first n UAs of each workload; such lines record it and are smoke runs only
//   (scripts/bench-charts.mjs refuses them). --allow-missing lets a run finish with exit 0 when
//   uasift is not built; without it the run still measures the others, then exits 3.
import { execFileSync } from 'node:child_process';
import { appendFileSync, existsSync, mkdirSync, readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import os from 'node:os';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';

const require = createRequire(import.meta.url);
const { CONTENDERS, REFERENCE, load, notApplicable } = require('./contenders.cjs');
const { WORKLOADS, workload, inputs, canonical } = require('./workloads.cjs');

const { values } = parseArgs({
  options: {
    label: { type: 'string' },
    'max-load': { type: 'string' },
    reps: { type: 'string' },
    limit: { type: 'string' },
    only: { type: 'string' },
    contenders: { type: 'string' },
    'allow-missing': { type: 'boolean' },
  },
  strict: true,
});

const positiveInt = (flag, text) => {
  const n = Number(text);
  if (!Number.isInteger(n) || n <= 0) throw new Error(`--${flag} must be a positive integer, not ${text}`);
  return n;
};
const list = (flag, text, known) => {
  const names = text.split(',');
  for (const n of names) if (!known.includes(n)) throw new Error(`--${flag}: unknown ${n}; known: ${known.join(', ')}`);
  return names;
};

if (values.label === undefined || !/^[a-z0-9][a-z0-9.-]*$/i.test(values.label)) {
  throw new Error('--label <name> is required: letters, digits, dots and dashes, e.g. github-ubuntu-24.04-x64');
}
if (values['max-load'] === undefined) throw new Error('--max-load <n> is required (the 1-minute load to wait below)');
const maxLoad = Number(values['max-load']);
if (!(maxLoad > 0)) throw new Error(`--max-load must be a positive number, not ${values['max-load']}`);
// Five fresh processes per cell is the method of docs/design/05-bench.md.
const reps = values.reps === undefined ? 5 : positiveInt('reps', values.reps);
const limit = values.limit === undefined ? null : positiveInt('limit', values.limit);
const workloads = values.only === undefined ? Object.keys(WORKLOADS) : list('only', values.only, Object.keys(WORKLOADS));
const wanted = values.contenders === undefined ? Object.keys(CONTENDERS) : list('contenders', values.contenders, Object.keys(CONTENDERS));

function cpuModel() {
  if (process.platform !== 'linux') return os.cpus()[0].model.trim();
  const line = readFileSync('/proc/cpuinfo', 'utf8').split('\n').find((l) => l.startsWith('model name'));
  if (line === undefined) throw new Error('/proc/cpuinfo has no "model name" line');
  return line.slice(line.indexOf(':') + 1).trim();
}
const machine = {
  machine: cpuModel(),
  vcpus: os.cpus().length,
  ramGB: Math.round(os.totalmem() / 2 ** 30),
  os: `${os.type()} ${os.release()} ${os.arch()}`,
  node: process.versions.node,
};

const resultsDir = new URL('./results/', import.meta.url);
const out = new URL(`./${new Date().toISOString().slice(0, 10)}-${values.label}.jsonl`, resultsDir);
if (existsSync(out)) throw new Error(`${fileURLToPath(out)} exists; move it away or pick another --label`);
mkdirSync(resultsDir, { recursive: true });
const write = (record) => appendFileSync(out, `${JSON.stringify(record)}\n`);

// Load every contender once here, for the output check and to learn which are available.
const loaded = {};
const missing = [];
for (const name of new Set([REFERENCE, ...wanted])) {
  try {
    loaded[name] = load(name);
  } catch (err) {
    if (name === REFERENCE) throw err;
    console.error(`error: ${err.message}`);
    console.error(`skipping ${name}; the other contenders are still measured`);
    missing.push(name);
  }
}
const active = wanted.filter((name) => loaded[name] !== undefined);
for (const name of active) {
  for (const op of ['result', 'cold', 'browser', 'allExt', 'isBot']) {
    if ((loaded[name].ops[op] === null) !== (notApplicable(name, op) !== null)) {
      throw new Error(`${name}: operation ${op} and its not-applicable reason disagree (bench/contenders.cjs)`);
    }
  }
}

// identity[workload][contender] = { identical, mismatches }; null for a non-drop-in contender,
// whose result has another shape and is never compared.
const identity = {};
for (const w of workloads) {
  const { op } = workload(w);
  const uas = inputs(w, limit);
  const expected = uas.map((ua) => canonical(loaded[REFERENCE].ops[op](ua)));
  identity[w] = {};
  for (const name of active) {
    const call = loaded[name].ops[op];
    if (call === null) continue;
    if (!loaded[name].dropIn || name === REFERENCE) {
      identity[w][name] = name === REFERENCE ? { identical: true, mismatches: 0 } : { identical: null, mismatches: null };
      continue;
    }
    let mismatches = 0;
    uas.forEach((ua, i) => {
      const got = canonical(call(ua));
      if (got === expected[i]) return;
      if (mismatches === 0) console.error(`${w} ${name}: first mismatch\n  ua:   ${ua}\n  got:  ${got}\n  want: ${expected[i]}`);
      mismatches += 1;
    });
    identity[w][name] = { identical: mismatches === 0, mismatches };
    console.error(`${w} ${name}: ${mismatches === 0 ? 'identical to' : `${mismatches} of ${uas.length} differ from`} ${REFERENCE} ${loaded[REFERENCE].version}`);
  }
}

async function waitForQuiet() {
  for (;;) {
    const load1 = os.loadavg()[0];
    if (load1 <= maxLoad) return load1;
    console.error(`load ${load1.toFixed(2)} > ${maxLoad}; waiting`);
    await new Promise((resolve) => setTimeout(resolve, 15000));
  }
}

for (const w of workloads) {
  for (const name of active) {
    const reason = notApplicable(name, workload(w).op);
    if (reason === null) continue;
    const c = loaded[name];
    write({ contender: name, package: c.package, version: c.version, workload: w, applicable: false, reason, limit, ...machine });
    console.error(`${name} ${w}: not applicable (${reason})`);
  }
}

const cellScript = fileURLToPath(new URL('./cell.mjs', import.meta.url));
for (let rep = 1; rep <= reps; rep++) {
  for (const w of workloads) {
    for (const name of active) {
      if (notApplicable(name, workload(w).op) !== null) continue;
      const load1 = await waitForQuiet();
      const line = execFileSync(process.execPath, [cellScript, name, w, limit === null ? 'all' : String(limit)], { encoding: 'utf8' });
      const cell = JSON.parse(line);
      write({ ...cell, applicable: true, rep, load1: Number(load1.toFixed(2)), ...identity[w][name], limit, ...machine });
      console.error(`${rep}/${reps} ${name} ${w}: ${cell.usPerUA.toFixed(3)} µs/UA, ${Math.round(cell.uasPerSecond)} UAs/s`);
    }
  }
}

console.error(`wrote ${fileURLToPath(out)}`);
if (missing.length > 0) {
  console.error(`not measured: ${missing.join(', ')}`);
  if (!values['allow-missing']) process.exit(3);
}
