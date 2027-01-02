'use strict';
// Strings made to be slow: 500 characters of one, two or three pieces of the rules, repeated.

const test = require('node:test');
const assert = require('node:assert');
const UAParser = require('@avarok/uasift');
const extensions = Object.values(require('@avarok/uasift/extensions'));
const { builtin } = require('../js/rules.js');

const PIECES = [...builtin.literals.split('\n').map((line) => line.split('\t')[0]),
  '; ', '(', ')', '/', '1', '.', '_', '-', ' ', 'a', 'build/', 'nexus ', 'x'];
const LENGTH = 500;
// Far above what a parse takes, and far below an explosion.
const LIMIT_MS = 250;

/** The same strings on every run (a 31-bit linear congruential generator). */
function chooser(seed) {
  let state = seed;
  return (list) => {
    state = (state * 1103515245 + 12345) % 2 ** 31;
    return list[Math.floor((state / 2 ** 31) * list.length)];
  };
}

function time(text) {
  const start = performance.now();
  UAParser(text, extensions);
  return performance.now() - start;
}

test('no repeated pieces of the rules make a parse slow', (t) => {
  const choose = chooser(7);
  let worst = { ms: 0, text: '' };
  for (let i = 0; i < 20_000; i++) {
    const unit = Array.from({ length: 1 + (i % 3) }, () => choose(PIECES)).join('');
    const text = (i % 4 === 0 ? 'android 9; ' : '') + unit.repeat(Math.ceil(LENGTH / unit.length));
    if (time(text) <= worst.ms) continue;
    // Again, twice: the first time may have been a compilation or a garbage collection.
    const ms = Math.min(time(text), time(text));
    if (ms > worst.ms) worst = { ms, text };
  }
  t.diagnostic(`slowest: ${worst.ms.toFixed(1)} ms for ${JSON.stringify(worst.text.slice(0, 60))}`);
  assert.ok(worst.ms < LIMIT_MS, JSON.stringify(worst));
});
