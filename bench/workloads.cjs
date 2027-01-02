'use strict';
// The workloads: which operation each makes and over which UA strings. One pass calls the
// operation once per UA, in order. The inputs are built here only, for run.mjs and cell.mjs.
//   traffic   the intoli `user-agents` sample (10,000 visitor profiles, repeats kept, so common
//             UAs weigh as they did in the traffic) followed by the 100 `top-user-agents`
//   corpus    every distinct UA of the public golden corpus, docs/spec/golden/core.jsonl.gz
//   first     require() and one parse of a modern desktop Chrome UA, timed together, in a process
//             that has done nothing else
//   latency   one modern desktop Chrome UA, LATENCY_REPEATS times
//   browser, extensions, isbot: the traffic UAs, with getBrowser(), all ten built-in
//             extensions, and isBot() respectively
const fs = require('node:fs');
const path = require('node:path');
const zlib = require('node:zlib');
const { createRequire } = require('node:module');

const fromBench = createRequire(path.join(__dirname, 'package.json'));
const CORPUS = path.join(__dirname, '..', 'docs', 'spec', 'golden', 'core.jsonl.gz');
const CHROME = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) '
  + 'Chrome/143.0.0.0 Safari/537.36';
const LATENCY_REPEATS = 10000;

/** Each process: WARMUP_PASSES untimed passes, then TIMED_PASSES timed ones; it reports their median. */
const WARMUP_PASSES = 1;
const TIMED_PASSES = 5;

function trafficUAs() {
  // The sample ships as dist/user-agents.json beside the CommonJS entry; it is not in `exports`.
  const file = path.join(path.dirname(fromBench.resolve('user-agents')), 'user-agents.json');
  const profiles = JSON.parse(fs.readFileSync(file, 'utf8'));
  const top = fromBench('top-user-agents');
  const uas = [...profiles.map((p) => p.userAgent), ...top];
  if (uas.some((ua) => typeof ua !== 'string' || ua === '')) throw new Error('traffic: a UA is not a non-empty string');
  return uas;
}

function corpusUAs() {
  const lines = zlib.gunzipSync(fs.readFileSync(CORPUS)).toString('utf8').split('\n').filter((l) => l !== '');
  const distinct = new Set();
  for (const line of lines) {
    const { ua } = JSON.parse(line);
    if (typeof ua !== 'string') throw new Error(`corpus: a line has no string ua: ${line.slice(0, 120)}`);
    distinct.add(ua);
  }
  return [...distinct];
}

const WORKLOADS = {
  traffic: { op: 'result', title: 'getResult(), real traffic', uas: trafficUAs },
  corpus: { op: 'result', title: 'getResult(), full corpus', uas: corpusUAs },
  first: { op: 'cold', title: 'load the package and parse once', uas: () => [CHROME], cold: true },
  latency: { op: 'result', title: 'getResult(), one Chrome UA', uas: () => Array(LATENCY_REPEATS).fill(CHROME) },
  browser: { op: 'browser', title: 'getBrowser(), real traffic', uas: trafficUAs },
  extensions: { op: 'allExt', title: '10 extensions, real traffic', uas: trafficUAs },
  isbot: { op: 'isBot', title: 'isBot(), real traffic', uas: trafficUAs },
};

function workload(name) {
  const w = WORKLOADS[name];
  if (!w) throw new Error(`unknown workload ${name}; known: ${Object.keys(WORKLOADS).join(', ')}`);
  return w;
}

/** The UAs of a workload; limit (smoke runs only) keeps the first `limit`, null keeps all. */
function inputs(name, limit) {
  const uas = workload(name).uas();
  return limit === null ? uas : uas.slice(0, limit);
}

const FIELDS = {
  browser: ['name', 'version', 'major', 'type'],
  cpu: ['architecture'],
  device: ['type', 'model', 'vendor'],
  engine: ['name', 'version'],
  os: ['name', 'version'],
};
const pick = (from, keys) => keys.map((key) => from[key] ?? null);

/** One operation's output as text, for comparing contenders: every field of a full parse, the
 * four fields of a browser, or the boolean. */
function canonical(value) {
  if (typeof value === 'boolean') return String(value);
  if (value.os === undefined) return JSON.stringify(pick(value, FIELDS.browser));
  return JSON.stringify(Object.keys(FIELDS).map((part) => pick(value[part], FIELDS[part])));
}

module.exports = { WORKLOADS, WARMUP_PASSES, TIMED_PASSES, workload, inputs, canonical };
