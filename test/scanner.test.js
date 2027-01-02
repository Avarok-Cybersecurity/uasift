'use strict';
// The first strings are searched literal by literal, later ones with the automaton: both have to
// find the same candidates.

const test = require('node:test');
const assert = require('node:assert');
const rules = require('../js/rules.js');
const { Candidates, BEFORE_BUILDING } = require('../js/scanner.js');
const golden = require('./support/golden.js');

const ASCII = /^[\0-\x7f]*$/;
const strings = golden.lines('core.jsonl.gz').map((l) => l.ua).filter((ua) => ASCII.test(ua))
  .filter((_, i) => i % 20 === 0);

for (const name of ['builtin', 'extensions']) {
  test(`${name}: the automaton finds what the search finds`, () => {
    const search = new Candidates(rules[name]);
    search.left = Infinity;
    const automaton = new Candidates(rules[name]);
    automaton.left = 0;
    let found = 0;
    for (const ua of strings) {
      search.find(ua);
      automaton.find(ua);
      assert.deepStrictEqual([...automaton.bits], [...search.bits], ua);
      if (automaton.bits.some((word) => word !== 0)) found++;
    }
    assert.ok(found > strings.length / 2, `${found} of ${strings.length} strings have candidates`);
  });
}

test('a family switches to the automaton by itself', () => {
  const candidates = new Candidates(rules.builtin);
  for (let i = 0; i < BEFORE_BUILDING; i++) candidates.find(strings[i]);
  assert.strictEqual(candidates.automaton, undefined);
  candidates.find(strings[0]);
  assert.notStrictEqual(candidates.automaton, undefined);
});
