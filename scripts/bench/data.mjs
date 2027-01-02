// Loads the benchmark JSON lines (bench/run.mjs) and reduces them per cell. The single source of
// the generated charts and table, and of every number quoted elsewhere.
import { readFileSync, readdirSync, existsSync } from 'node:fs';
import { join } from 'node:path';

/**
 * The newest bench/results/<YYYY-MM-DD>-<label>.jsonl, as a path relative to root, or null when
 * there is none yet.
 */
export function newestResults(root, label) {
  const dir = join(root, 'bench', 'results');
  if (!existsSync(dir)) return null;
  const pattern = new RegExp(`^\\d{4}-\\d{2}-\\d{2}-${label.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}\\.jsonl$`);
  const files = readdirSync(dir).filter((f) => pattern.test(f)).sort();
  return files.length === 0 ? null : `bench/results/${files[files.length - 1]}`;
}

const machineOf = (r) => `${r.machine}, ${r.vcpus} vCPUs, ${r.ramGB} GB RAM, ${r.os}, Node ${r.node}`;

/** Parses and validates one results file: { records, machine }. */
export function loadRecords(file) {
  const records = readFileSync(file, 'utf8').split('\n').filter((l) => l.trim() !== '').map((l) => JSON.parse(l));
  if (records.length === 0) throw new Error(`${file}: no records`);
  const smoke = records.filter((r) => r.limit !== null);
  if (smoke.length > 0) throw new Error(`${file}: ${smoke.length} records come from a --limit smoke run`);
  const machines = new Set(records.map(machineOf));
  if (machines.size !== 1) throw new Error(`${file}: records mix machines: ${[...machines].join(' | ')}`);
  return { records, machine: [...machines][0] };
}

export function median(values) {
  if (values.length === 0) return null;
  const s = [...values].sort((a, b) => a - b);
  const mid = Math.floor(s.length / 2);
  return s.length % 2 === 1 ? s[mid] : (s[mid - 1] + s[mid]) / 2;
}

/** Nearest-rank percentile (p in 0..100). */
export function percentile(values, p) {
  if (values.length === 0) return null;
  const s = [...values].sort((a, b) => a - b);
  return s[Math.max(0, Math.ceil((p / 100) * s.length) - 1)];
}

/**
 * One cell: { na: reason } when the library has no such call, null when the cell is absent,
 * else { ups, p50, p99, uas, identical, mismatches, reps }. ups is the median UAs per second of
 * the processes; p50 and p99 are over the processes' per-UA microseconds.
 */
export function cell(records, contender, workload) {
  const mine = records.filter((r) => r.contender === contender && r.workload === workload);
  const na = mine.filter((r) => r.applicable === false);
  const timed = mine.filter((r) => r.applicable === true);
  if (na.length > 0 && timed.length > 0) throw new Error(`${contender}/${workload}: both timed and not applicable`);
  if (na.length > 0) return { na: na[0].reason };
  if (timed.length === 0) return null;
  const one = (field) => {
    const seen = new Set(timed.map((r) => JSON.stringify(r[field])));
    if (seen.size !== 1) throw new Error(`${contender}/${workload}: records disagree on ${field}`);
    return timed[0][field];
  };
  const us = timed.map((r) => r.usPerUA);
  return {
    ups: median(timed.map((r) => r.uasPerSecond)),
    p50: median(us),
    p99: percentile(us, 99),
    uas: one('uas'),
    identical: one('identical'),
    mismatches: one('mismatches'),
    reps: timed.length,
  };
}

/** The version a contender reported; fails if its records disagree or it has none. */
export function versionOf(records, contender) {
  const seen = new Set(records.filter((r) => r.contender === contender).map((r) => r.version));
  if (seen.size !== 1) throw new Error(`${contender}: versions ${[...seen].join(', ') || 'none recorded'}`);
  return [...seen][0];
}

/** The number of processes per timed cell; fails unless every timed cell has the same. */
export function repsOf(records) {
  const counts = new Map();
  for (const r of records.filter((x) => x.applicable === true)) {
    const key = `${r.contender}/${r.workload}`;
    counts.set(key, (counts.get(key) ?? 0) + 1);
  }
  const distinct = new Set(counts.values());
  if (distinct.size !== 1) throw new Error(`cells have different process counts: ${[...counts].map(([k, n]) => `${k}=${n}`).join(', ')}`);
  return [...distinct][0];
}

/** The highest 1-minute load any process started at. */
export const maxLoad = (records) => Math.max(...records.filter((r) => r.applicable === true).map((r) => r.load1));

const fixed = (v) => v.toFixed(v >= 100 ? 0 : v >= 10 ? 1 : 2);
export function fmtUps(v) {
  if (v === null) return '–';
  if (v >= 1e6) return `${fixed(v / 1e6)}M/s`;
  if (v >= 1e3) return `${fixed(v / 1e3)}k/s`;
  return `${fixed(v)}/s`;
}
export const fmtUs = (v) => (v === null ? '–' : `${fixed(v)} µs`);
export const fmtCount = (n) => String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ',');
/** How many times faster `ours` is than `theirs`, from throughputs. */
export const fmtRatio = (ours, theirs) => `${(ours / theirs).toFixed(2)}×`;
