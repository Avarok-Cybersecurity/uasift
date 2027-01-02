'use strict';
// Runs the generated rules (rules.js). One pass over the string finds the literals the rules
// need; only rules whose literals are all there are tried, in order, and the first that matches
// decides. The matching itself is the engine's own RegExp.

const rules = require('./rules.js');
const { Candidates } = require('./scanner.js');

/** Key numbers of rules.js. */
const KEY_NAMES = ['name', 'version', 'major', 'type', 'vendor', 'model', 'architecture'];
const NO_VALUES = Object.freeze(new Array(KEY_NAMES.length).fill(undefined));

/** The rules of each list as `[regex, props]`, with the number of the list's first rule. */
function flatten(family) {
  const lists = {};
  let from = 0;
  for (const [name, groups] of Object.entries(family.lists)) {
    const flat = [];
    for (const [regexes, props] of groups) for (const regex of regexes) flat.push({ regex, props });
    lists[name] = { from, to: from + flat.length, flat };
    from += flat.length;
  }
  return lists;
}

/** One family, built when first used and kept. `last` is the string its bits belong to. */
function makeFamily(source) {
  return { source, candidates: undefined, lists: undefined, last: undefined };
}

const BUILTIN = makeFamily(rules.builtin);
const EXTENSIONS = makeFamily(rules.extensions);

/** Runs the list `name` of `family` on `str`: its values by key number, or undefined. */
function run(family, name, str) {
  if (family.candidates === undefined) {
    family.candidates = new Candidates(family.source);
    family.lists = flatten(family.source);
  }
  const list = family.lists[name];
  if (list === undefined) return undefined;
  if (family.last !== str) {
    family.candidates.find(str);
    family.last = str;
  }
  const bits = family.candidates.bits;
  const { from, to, flat } = list;
  for (let w = from >>> 5; w <= (to - 1) >>> 5; w++) {
    let word = bits[w];
    while (word !== 0) {
      const id = w * 32 + 31 - Math.clz32(word & -word);
      word &= word - 1;
      if (id < from) continue;
      if (id >= to) return undefined;
      const rule = flat[id - from];
      const match = rule.regex.exec(str);
      if (match !== null) return values(rule.props, match);
    }
  }
  return undefined;
}

function values(props, match) {
  const out = NO_VALUES.slice();
  for (let i = 0; i < props.length; i++) {
    const p = props[i];
    const capture = match[i + 1];
    switch (p[0]) {
      case 0: out[p[1]] = capture || undefined; break;
      case 1: out[p[1]] = p[2]; break;
      case 2: out[p[1]] = p[2](capture); break;
      case 3: out[p[1]] = capture ? p[2](capture) : undefined; break;
      case 4: out[p[1]] = capture ? capture.replace(p[2], p[3]) : undefined; break;
      default: out[p[1]] = capture ? p[4](capture.replace(p[2], p[3])) : undefined;
    }
  }
  return out;
}

/** The lists each built-in extension (by its number, in export order) runs per component. */
const LISTS = [
  { browser: ['clis', 'fetchers', 'crawlers', 'libraries'], os: ['fetchers'] },
  { browser: ['clis'] },
  { browser: ['crawlers'] },
  { device: ['extradevices'] },
  { browser: ['emails'] },
  { browser: ['fetchers'], os: ['fetchers'] },
  { browser: ['inapps'] },
  { browser: ['libraries'] },
  { browser: ['mediaplayers'] },
  { device: ['vehicles'] },
].map((lists) => {
  const named = {};
  for (const comp of Object.keys(lists)) named[comp] = lists[comp].map((table) => `${table}.${comp}`);
  return named;
});

/** The values the built-in rules give for a component of `str`, or undefined. */
function builtin(str, comp) {
  return run(BUILTIN, BUILTIN_LISTS[comp], str);
}

const BUILTIN_LISTS = {
  browser: 'builtin.browser',
  cpu: 'builtin.cpu',
  device: 'builtin.device',
  engine: 'builtin.engine',
  os: 'builtin.os',
};

/** The values built-in extension number `ext` gives for a component of `str`, or undefined. */
function extension(str, comp, ext) {
  const names = LISTS[ext][comp];
  if (names === undefined) return undefined;
  for (let i = 0; i < names.length; i++) {
    const found = run(EXTENSIONS, names[i], str);
    if (found !== undefined) return found;
  }
  return undefined;
}

module.exports = { KEY_NAMES, NO_VALUES, builtin, extension };
