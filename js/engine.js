'use strict';
// Runs the generated rules (rules.js). One pass over the string finds the literals the rules
// need; only rules whose literals are all there are tried, in order, and the first that matches
// decides. The matching itself is the engine's own RegExp.

const rules = require('./rules.js');

/** Key numbers of rules.js. */
const KEY_NAMES = ['name', 'version', 'major', 'type', 'vendor', 'model', 'architecture'];
const NO_VALUES = Object.freeze(new Array(KEY_NAMES.length).fill(undefined));

/** Lower-case code of each character code below 128. */
const FOLD = new Uint8Array(128);
for (let c = 0; c < 128; c++) FOLD[c] = c >= 65 && c <= 90 ? c + 32 : c;

/** Reads the `literals` text into a trie: children by character, and the hits of each node. */
function trie(text) {
  const root = { children: new Map(), prefix: [], factor: [], id: 0 };
  const nodes = [root];
  for (const line of text.split('\n')) {
    const tab = line.indexOf('\t');
    let node = root;
    for (let i = 0; i < tab; i++) {
      const c = line.charCodeAt(i);
      let child = node.children.get(c);
      if (child === undefined) {
        child = { children: new Map(), prefix: [], factor: [], id: nodes.length };
        nodes.push(child);
        node.children.set(c, child);
      }
      node = child;
    }
    for (const hit of line.slice(tab + 1).split(',')) {
      (hit.endsWith('f') ? node.factor : node.prefix).push(parseInt(hit, 10));
    }
  }
  return nodes;
}

/** The literal automaton (Aho-Corasick, every transition filled in) of one rule family. */
class Scanner {
  constructor(family) {
    const nodes = trie(family.literals);
    this.charClass = new Uint8Array(128);
    let classes = 1;
    for (const node of nodes) {
      for (const c of node.children.keys()) if (this.charClass[c] === 0) this.charClass[c] = classes++;
    }
    for (let c = 65; c <= 90; c++) this.charClass[c] = this.charClass[c + 32];
    this.next = new Uint32Array(nodes.length * classes);
    this.hits = new Array(nodes.length).fill(undefined);
    this.classes = classes;
    this.fill(nodes, classes);
    let size = 0;
    for (const list of Object.values(family.lists)) for (const group of list) size += group[0].length;
    this.words = (size >>> 5) + 1;
    this.noPrefix = this.bits(family.noPrefix);
    this.noFactor = this.bits(family.noFactor);
    this.prefix = new Int32Array(this.words);
    this.factor = new Int32Array(this.words);
  }

  /** Breadth first: a missing transition is the one of the longest proper suffix. */
  fill(nodes, classes) {
    const fail = new Uint32Array(nodes.length);
    const queue = [nodes[0]];
    for (let q = 0; q < queue.length; q++) {
      const node = queue[q];
      const suffix = fail[node.id];
      const own = [this.bits(node.prefix), this.bits(node.factor)];
      const hit = node.prefix.length + node.factor.length > 0;
      this.hits[node.id] = hit ? { own, more: this.hits[suffix] } : this.hits[suffix];
      if (q > 0) this.next.copyWithin(node.id * classes, suffix * classes, (suffix + 1) * classes);
      for (const [c, child] of node.children) {
        const slot = node.id * classes + this.charClass[c];
        fail[child.id] = q === 0 ? 0 : this.next[slot];
        this.next[slot] = child.id;
        queue.push(child);
      }
    }
  }

  /** `[word, bits, word, bits, ...]` for a list of rule numbers. */
  bits(ids) {
    const words = new Map();
    for (const id of ids) words.set(id >>> 5, (words.get(id >>> 5) || 0) | (1 << (id & 31)));
    return Int32Array.from([...words].flat());
  }

  /** Finds the rules that can match `str`; their bits are left in `this.prefix`. */
  scan(str) {
    const { next, hits, classes, charClass, prefix, factor, words } = this;
    prefix.fill(0);
    factor.fill(0);
    mark(prefix, this.noPrefix);
    mark(factor, this.noFactor);
    let state = 0;
    for (let i = 0; i < str.length; i++) {
      const c = str.charCodeAt(i);
      state = c < 128 ? next[state * classes + charClass[c]] : 0;
      for (let hit = hits[state]; hit !== undefined; hit = hit.more) {
        mark(prefix, hit.own[0]);
        mark(factor, hit.own[1]);
      }
    }
    for (let w = 0; w < words; w++) prefix[w] &= factor[w];
  }
}

function mark(into, bits) {
  for (let i = 0; i < bits.length; i += 2) into[bits[i]] |= bits[i + 1];
}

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
  return { source, scanner: undefined, lists: undefined, last: undefined };
}

const BUILTIN = makeFamily(rules.builtin);
const EXTENSIONS = makeFamily(rules.extensions);

/** Runs the list `name` of `family` on `str`: its values by key number, or undefined. */
function run(family, name, str) {
  if (family.scanner === undefined) {
    family.scanner = new Scanner(family.source);
    family.lists = flatten(family.source);
  }
  const list = family.lists[name];
  if (list === undefined) return undefined;
  if (family.last !== str) {
    family.scanner.scan(str);
    family.last = str;
  }
  const bits = family.scanner.prefix;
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
