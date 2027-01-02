'use strict';
// The libraries the benchmark compares. Each contender is reduced to the same operations
// (one per kind of call a workload makes), or null where the library has no such call; a null
// operation makes the cell not applicable, it is never emulated.
//   result(ua)  -> the full parse, as the library returns it
//   browser(ua) -> the browser component only
//   allExt(ua)  -> the full parse with all ten built-in extensions
//   cold(ua)    -> result(ua), timed from before the library was loaded
//   isBot(ua)   -> bot detection from the UA string
// ua-parser-js 2.0.11 is the reference: it is only required and called (black box).
const fs = require('node:fs');
const path = require('node:path');
const { createRequire } = require('node:module');

const root = path.join(__dirname, '..');
const fromBench = createRequire(path.join(__dirname, 'package.json'));
// Resolving from the repository root lets the package refer to itself by name, so uasift's
// subpaths go through its own `exports` map exactly as a user's require() would.
const fromRoot = createRequire(path.join(root, 'package.json'));

const SELF = '@avarok/uasift';

/** The manifest of a package installed under bench/node_modules (packages need not export it). */
const manifest = (dir) => JSON.parse(fs.readFileSync(path.join(dir, 'package.json'), 'utf8'));
const installed = (alias) => manifest(path.join(__dirname, 'node_modules', alias)).version;
// The ten built-in extensions, in the export order of `<package>/extensions` (docs/spec/02 §5).
const EXTENSION_NAMES = ['Bots', 'CLIs', 'Crawlers', 'ExtraDevices', 'Emails', 'Fetchers', 'InApps',
  'Libraries', 'MediaPlayers', 'Vehicles'];

function cargoVersion() {
  const toml = fs.readFileSync(path.join(root, 'Cargo.toml'), 'utf8');
  return /\[workspace\.package\]\nversion = "([^"]+)"/.exec(toml)[1];
}

/** The four operations of a drop-in ua-parser-js API; ext and bots are null when absent. */
function uaParserOps(UAParser, ext, bots) {
  const one = new UAParser();
  const all = ext === null ? null : EXTENSION_NAMES.map((name) => {
    if (!ext[name]) throw new Error(`extensions subpath has no ${name}`);
    return ext[name];
  });
  return {
    result: (ua) => UAParser(ua),
    browser: (ua) => one.setUA(ua).getBrowser(),
    allExt: all === null ? null : (ua) => UAParser(ua, all),
    isBot: bots === null ? null : (ua) => bots.isBot(ua),
  };
}

const NO_EXTENSIONS = 'has no built-in extensions';
const NO_BOT_DETECTION = 'has no bot-detection call';

const CONTENDERS = {
  uasift: {
    display: 'uasift',
    package: SELF,
    dropIn: true,
    load() {
      if (!fs.existsSync(path.join(root, 'package.json'))) throw new Error('uasift: the repository has no package.json yet');
      const pkg = manifest(root);
      if (pkg.name !== SELF) throw new Error(`uasift: the repository package is ${pkg.name}, not ${SELF}`);
      try {
        return {
          version: pkg.version,
          ops: uaParserOps(fromRoot(SELF), fromRoot(`${SELF}/extensions`), fromRoot(`${SELF}/bot-detection`)),
        };
      } catch (err) {
        throw new Error(`uasift does not resolve (run npm ci first): ${err.message}`);
      }
    },
  },
  // The Rust crate, built from crates/uasift and timed by its own example in a process without
  // Node. Only the full parse is timed. Its output is checked by crates/uasift/tests/golden.rs.
  crate: {
    display: 'uasift crate (Rust)',
    package: 'uasift (crates.io)',
    dropIn: false,
    native: path.join(root, 'target', 'release', 'examples', 'throughput'),
    notApplicable: {
      cold: 'is not loaded by Node',
      browser: 'is timed on the full parse only',
      allExt: 'is timed on the full parse only',
      isBot: 'is timed on the full parse only',
    },
    load() {
      if (!fs.existsSync(CONTENDERS.crate.native)) {
        throw new Error('crate is not built: cargo build --release -p uasift --example throughput');
      }
      const inRust = () => { throw new Error('the crate is timed outside Node'); };
      return { version: cargoVersion(), ops: { result: inRust, browser: null, allExt: null, isBot: null } };
    },
  },
  ua2: {
    display: 'ua-parser-js',
    package: 'ua-parser-js',
    dropIn: true,
    load: () => ({
      version: installed('ua2'),
      ops: uaParserOps(fromBench('ua2'), fromBench('ua2/extensions'), fromBench('ua2/bot-detection')),
    }),
  },
  ua1: {
    display: 'ua-parser-js',
    package: 'ua-parser-js',
    dropIn: true,
    notApplicable: { allExt: NO_EXTENSIONS, isBot: NO_BOT_DETECTION },
    load: () => ({
      version: installed('ua1'),
      ops: uaParserOps(fromBench('ua1'), null, null),
    }),
  },
  // Not a drop-in: a different API and result shape, so its output is never compared.
  bowser: {
    display: 'bowser',
    package: 'bowser',
    dropIn: false,
    notApplicable: { allExt: NO_EXTENSIONS, isBot: NO_BOT_DETECTION },
    load() {
      const Bowser = fromBench('bowser');
      return {
        version: installed('bowser'),
        ops: {
          result: (ua) => Bowser.parse(ua),
          browser: (ua) => Bowser.getParser(ua, true).getBrowser(),
          allExt: null,
          isBot: null,
        },
      };
    },
  },
};

/** The reference every drop-in contender's output is compared with. */
const REFERENCE = 'ua2';

function contender(name) {
  const c = CONTENDERS[name];
  if (!c) throw new Error(`unknown contender ${name}; known: ${Object.keys(CONTENDERS).join(', ')}`);
  return c;
}

/** Loads a contender: { name, display, package, dropIn, version, ops }. Throws with a clear message. */
function load(name) {
  const c = contender(name);
  const { version, ops } = c.load();
  // `cold` is a full parse too; cell.mjs times the loading with it.
  const cold = c.native ? null : ops.result;
  return { name, display: c.display, package: c.package, dropIn: c.dropIn, native: c.native, version, ops: { ...ops, cold } };
}

/** Why a contender cannot run an operation, or null when it can. Needs no loading. */
function notApplicable(name, op) {
  const reason = contender(name).notApplicable?.[op];
  return reason === undefined ? null : `${contender(name).package} ${reason}`;
}

module.exports = { CONTENDERS, REFERENCE, load, notApplicable };
