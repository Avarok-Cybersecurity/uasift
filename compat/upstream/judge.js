'use strict';
// Judges every case of the fetched upstream test data (argv[2]) per SOURCES.md §4.2-§4.3. The
// data files are loaded and evaluated; nothing of them is printed, only counts per group. Fails
// unless every count is the one in expected.json, in both directions.

const fs = require('node:fs');
const path = require('node:path');

const [, , dataDir] = process.argv;
const expected = require('./expected.json');
const repo = path.join(__dirname, '..', '..');
const oracleRequire = require('node:module').createRequire(path.join(repo, 'compat', 'oracle', 'package.json'));
const libs = {
  oracle: { UAParser: oracleRequire('ua-parser-js'), ext: oracleRequire('ua-parser-js/extensions') },
  ours: { UAParser: require('@avarok/uasift'), ext: require('@avarok/uasift/extensions') },
};

process.on('uncaughtException', (err) => {
  console.error(`judge: ${err && err.constructor && err.constructor.name}`);
  process.exit(2);
});

const EXTENSION_FILES = {
  cli: 'CLIs', crawler: 'Crawlers', email: 'Emails', 'extra-devices': 'ExtraDevices',
  fetcher: 'Fetchers', inapp: 'InApps', library: 'Libraries', mediaplayer: 'MediaPlayers',
  vehicle: 'Vehicles',
};
const GETTER = { browser: 'getBrowser', device: 'getDevice', os: 'getOS', cpu: 'getCPU', engine: 'getEngine' };

const want = (v) => (v === 'undefined' ? undefined : v);
const meets = (actual, expect) => Object.keys(expect).every((k) => actual[k] === want(expect[k]));
const pick = (actual, expect) => Object.fromEntries(Object.keys(expect).map((k) => [k, actual[k]]));

function safely(fn) {
  try {
    return fn();
  } catch (err) {
    return { threw: `${err && err.constructor && err.constructor.name}: ${err && err.message}` };
  }
}

const groups = {};
function judge(group, expect, evaluate) {
  const g = (groups[group] ||= { passed: 0, cases: 0 });
  g.cases++;
  const ref = safely(() => evaluate(libs.oracle));
  const got = safely(() => evaluate(libs.ours));
  const ok = meets(ref, expect) ? meets(got, expect)
    : JSON.stringify(pick(got, expect)) === JSON.stringify(pick(ref, expect));
  if (ok) g.passed++;
}

function jsonFiles(dir) {
  return fs.existsSync(dir) ? fs.readdirSync(dir).filter((f) => f.endsWith('.json')).sort() : [];
}

for (const comp of ['browser', 'device', 'os', 'cpu', 'engine']) {
  const dir = path.join(dataDir, 'ua', comp);
  for (const file of jsonFiles(dir)) {
    for (const c of JSON.parse(fs.readFileSync(path.join(dir, file), 'utf8'))) {
      judge(comp, c.expect, (lib) => new lib.UAParser(c.ua)[GETTER[comp]]());
    }
  }
}

const extDir = path.join(dataDir, 'ua', 'extension');
for (const file of jsonFiles(extDir)) {
  const name = EXTENSION_FILES[path.basename(file, '.json')];
  if (name === undefined) throw new Error(`no extension object for ${file}`);
  for (const c of JSON.parse(fs.readFileSync(path.join(extDir, file), 'utf8'))) {
    const comp = 'vendor' in c.expect || 'model' in c.expect ? 'device' : 'browser';
    judge(`extension/${path.basename(file, '.json')}`, c.expect,
      (lib) => new lib.UAParser(c.ua, lib.ext[name]).getResult()[comp]);
  }
}

const chFile = path.join(dataDir, 'ua-ch', 'headers.js');
if (fs.existsSync(chFile)) {
  for (const c of require(chFile)) {
    for (const comp of Object.keys(c.expect)) {
      judge('ua-ch', c.expect[comp],
        (lib) => lib.UAParser(c.headers).withClientHints()[comp]);
    }
  }
}

let cases = 0;
let passed = 0;
for (const [group, g] of Object.entries(groups)) {
  cases += g.cases;
  passed += g.passed;
  console.log(`${group}: ${g.passed}/${g.cases}`);
}
console.log(`\nupstream suite: ${passed}/${cases} cases pass`);
const changed = [...new Set([...Object.keys(groups), ...Object.keys(expected)])]
  .filter((name) => JSON.stringify(groups[name]) !== JSON.stringify(expected[name]));
for (const name of changed) {
  console.error(`${name}: expected.json says ${JSON.stringify(expected[name])}, found ${JSON.stringify(groups[name])}`);
}
process.exit(changed.length === 0 && cases > 0 ? 0 : 1);
