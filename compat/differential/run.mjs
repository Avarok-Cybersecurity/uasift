// Black-box differential: ua-parser-js 2.0.11 (compat/oracle, installed, never read) and uasift
// on the same inputs: every golden UA and header record, plus seeded variants (token shuffles,
// splices, truncations, case changes, padding, random headers), under no extension, each built-in
// extension and the CLI set. Exits 1 when a golden input differs that neither compat/unexplained.json
// nor known.json names, or when fewer than 99.9 % of the seeded variants agree.
//   node compat/differential/run.mjs [--count N] [--seed S] [--show K]
import { createRequire } from 'node:module';
import { readFileSync } from 'node:fs';
import { gunzipSync } from 'node:zlib';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const require = createRequire(import.meta.url);
const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, '..', '..');
const arg = (name, fallback) => {
  const i = process.argv.indexOf(name);
  return i < 0 ? fallback : Number(process.argv[i + 1]);
};
const COUNT = arg('--count', 20000);
const SEED = arg('--seed', 11);
const SHOW = arg('--show', 20);
const LEAST = 0.999;
const known = new Set(['../unexplained.json', 'known.json']
  .flatMap((file) => JSON.parse(readFileSync(join(here, file), 'utf8'))));

const oracleRequire = createRequire(join(here, '..', 'oracle', 'package.json'));
const oracle = {
  UAParser: oracleRequire('ua-parser-js'),
  ext: oracleRequire('ua-parser-js/extensions'),
};
const ours = { UAParser: require('@avarok/uasift'), ext: require('@avarok/uasift/extensions') };
const { uaVariants, headerVariants } = require('./variants.js');

const golden = (name) => gunzipSync(readFileSync(join(root, 'docs/spec/golden', name)))
  .toString('utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l));

const EXT_NAMES = ['none', ...Object.keys(ours.ext), 'cli'];
function extOf(lib, name) {
  if (name === 'none') return undefined;
  if (name === 'cli') return ['Bots', 'Emails', 'ExtraDevices', 'InApps', 'Vehicles'].map((n) => lib.ext[n]);
  return lib.ext[name];
}

function outcome(fn) {
  try {
    return JSON.stringify(fn());
  } catch (err) {
    return `threw ${err && err.constructor && err.constructor.name}: ${err && err.message}`;
  }
}

const core = golden('core.jsonl.gz').map((l) => l.ua);
const extUAs = golden('extensions.jsonl.gz').map((l) => l.ua);
const allUAs = [...new Set([...core, ...extUAs])];
const chHeaders = golden('client-hints.jsonl.gz').map((l) => l.headers);
const generated = uaVariants(allUAs, COUNT, SEED);
const headers = headerVariants(chHeaders, allUAs, Math.floor(COUNT / 4), SEED + 1);

const groups = {};
const diffs = [];
function compare(group, origin, input, run) {
  const g = (groups[`${origin} ${group}`] ||= { origin, cases: 0, differ: 0 });
  g.cases++;
  const want = outcome(() => run(oracle));
  const got = outcome(() => run(ours));
  if (want !== got) {
    g.differ++;
    if (diffs.length < SHOW) diffs.push({ group, input, expected: want, actual: got });
  }
}

function compareUA(origin, ua) {
  for (const name of EXT_NAMES) {
    compare(`user agents, extension ${name}`, origin, ua, (lib) => (name === 'none' ? lib.UAParser(ua)
      : new lib.UAParser(extOf(lib, name)).setUA(ua).getResult()));
  }
}
function compareHeaders(origin, h) {
  compare('headers', origin, h, (lib) => lib.UAParser(h).withClientHints());
  compare('headers, extension cli', origin, h, (lib) => lib.UAParser(extOf(lib, 'cli'), h).withClientHints());
}

allUAs.filter((ua) => !known.has(ua)).forEach((ua) => compareUA('recorded', ua));
generated.forEach((ua) => compareUA('variant', ua));
chHeaders.filter((h) => !Object.values(h).some((value) => known.has(value)))
  .forEach((h) => compareHeaders('recorded', h));
headers.forEach((h) => compareHeaders('variant', h));

const sums = { recorded: { cases: 0, differ: 0 }, variant: { cases: 0, differ: 0 } };
for (const [group, g] of Object.entries(groups)) {
  sums[g.origin].cases += g.cases;
  sums[g.origin].differ += g.differ;
  console.log(`${group}: ${g.cases - g.differ}/${g.cases} agree`);
}
for (const [origin, { cases, differ }] of Object.entries(sums)) {
  console.log(`differential, ${origin}: ${cases - differ}/${cases} cases agree`);
}
for (const d of diffs) {
  console.log(`\n[${d.group}] ${JSON.stringify(d.input)}\n  2.0.11: ${d.expected}\n  uasift: ${d.actual}`);
}
const { recorded, variant } = sums;
process.exit(recorded.differ === 0 && variant.differ <= (1 - LEAST) * variant.cases ? 0 : 1);
