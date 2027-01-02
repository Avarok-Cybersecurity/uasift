'use strict';
// Which rules can match a string: those whose literals are in it. Every rule names one list of
// literals to start with and one more that has to be there (rules.js, `literals`).

/** Strings of a family that are searched without its automaton, which takes as long to build as
 * it saves on some dozens of them. A page that parses one string never builds it. */
const BEFORE_BUILDING = 32;

/** Lower-case code of each character code below 128. */
const FOLD = new Uint8Array(128);
for (let c = 0; c < 128; c++) FOLD[c] = c >= 65 && c <= 90 ? c + 32 : c;

/** `text` as `[literal, rules it starts, rules it is the other literal of]`. */
function parse(text) {
  return text.split('\n').map((line) => {
    const [literal, hits] = line.split('\t');
    const prefix = [];
    const factor = [];
    for (const hit of hits.split(',')) (hit.endsWith('f') ? factor : prefix).push(parseInt(hit, 10));
    return [literal, pairs(prefix), pairs(factor)];
  });
}

/** `[word, bits, word, bits, ...]` for a list of rule numbers. */
function pairs(ids) {
  const words = new Map();
  for (const id of ids) words.set(id >>> 5, (words.get(id >>> 5) || 0) | (1 << (id & 31)));
  return [...words].flat();
}

function mark(into, bits) {
  for (let i = 0; i < bits.length; i += 2) into[bits[i]] |= bits[i + 1];
}

/** The literal automaton (Aho-Corasick, every transition filled in). */
class Automaton {
  constructor(literals) {
    this.charClass = new Uint8Array(128);
    let classes = 1;
    const nodes = [{ children: new Map(), hit: undefined, id: 0 }];
    for (const [literal, prefix, factor] of literals) {
      let node = nodes[0];
      for (let i = 0; i < literal.length; i++) {
        const c = literal.charCodeAt(i);
        if (this.charClass[c] === 0) this.charClass[c] = classes++;
        let child = node.children.get(c);
        if (child === undefined) {
          child = { children: new Map(), hit: undefined, id: nodes.length };
          nodes.push(child);
          node.children.set(c, child);
        }
        node = child;
      }
      node.hit = { prefix, factor, more: undefined };
    }
    for (let c = 65; c <= 90; c++) this.charClass[c] = this.charClass[FOLD[c]];
    this.classes = classes;
    this.next = new Uint32Array(nodes.length * classes);
    this.hits = new Array(nodes.length).fill(undefined);
    this.fill(nodes);
  }

  /** Breadth first: a missing transition is the one of the longest proper suffix. */
  fill(nodes) {
    const { classes } = this;
    const fail = new Uint32Array(nodes.length);
    const queue = [nodes[0]];
    for (let q = 0; q < queue.length; q++) {
      const node = queue[q];
      const suffix = fail[node.id];
      if (node.hit !== undefined) node.hit.more = this.hits[suffix];
      this.hits[node.id] = node.hit || this.hits[suffix];
      if (q > 0) this.next.copyWithin(node.id * classes, suffix * classes, (suffix + 1) * classes);
      for (const [c, child] of node.children) {
        const slot = node.id * classes + this.charClass[c];
        fail[child.id] = q === 0 ? 0 : this.next[slot];
        this.next[slot] = child.id;
        queue.push(child);
      }
    }
  }

  scan(str, prefix, factor) {
    const { next, hits, classes, charClass } = this;
    let state = 0;
    for (let i = 0; i < str.length; i++) {
      const c = str.charCodeAt(i);
      state = c < 128 ? next[state * classes + charClass[c]] : 0;
      for (let hit = hits[state]; hit !== undefined; hit = hit.more) {
        mark(prefix, hit.prefix);
        mark(factor, hit.factor);
      }
    }
  }
}

/** The same marks as `Automaton.scan`, one literal at a time. (`toLowerCase` also turns a few
 * characters outside ASCII into ASCII ones: then a rule too many is tried, and does not match.) */
function search(literals, str, prefix, factor) {
  const lower = str.toLowerCase();
  for (const entry of literals) {
    if (lower.includes(entry[0])) {
      mark(prefix, entry[1]);
      mark(factor, entry[2]);
    }
  }
}

/** The rules of one family that can match a string, as bits by rule number. */
class Candidates {
  constructor(family) {
    this.literals = parse(family.literals);
    this.left = BEFORE_BUILDING;
    this.automaton = undefined;
    let size = 0;
    for (const list of Object.values(family.lists)) for (const group of list) size += group[0].length;
    const words = (size >>> 5) + 1;
    this.noPrefix = pairs(family.noPrefix);
    this.noFactor = pairs(family.noFactor);
    this.bits = new Int32Array(words);
    this.factor = new Int32Array(words);
  }

  /** Leaves the candidates for `str` in `this.bits`. */
  find(str) {
    const { bits, factor } = this;
    bits.fill(0);
    factor.fill(0);
    mark(bits, this.noPrefix);
    mark(factor, this.noFactor);
    if (this.left > 0) {
      this.left -= 1;
      search(this.literals, str, bits, factor);
    } else {
      if (this.automaton === undefined) this.automaton = new Automaton(this.literals);
      this.automaton.scan(str, bits, factor);
    }
    for (let w = 0; w < bits.length; w++) bits[w] &= factor[w];
  }
}

module.exports = { Candidates, BEFORE_BUILDING };
